import './style.css';

const form = document.querySelector('#generator-form');
const generateButton = document.querySelector('#generate-button');
const formStatus = document.querySelector('#form-status');
const themeToggle = document.querySelector('#theme-toggle');
const themeLabel = document.querySelector('#theme-label');

const fileFields = ['shot', 'shot1', 'shot2', 'shot3', 'logo', 'bg1', 'bg2', 'bg3'];
const filesByField = new Map(fileFields.map((name) => [name, []]));
const slides = [
  { endpoint: '/generate', fields: ['shot', 'logo', 'title', 'heading', 'highlight', 'desc'], background: 'bg1' },
  { endpoint: '/generate2', fields: ['shot'], background: 'bg2' },
  { endpoint: '/generate3', fields: ['shot1', 'shot2', 'shot3', 'logo'], background: 'bg3' },
];
const requiredImages = ['shot', 'shot1', 'shot2', 'shot3'];
let draggedLogoIndex = null;
let generationInProgress = false;
const MAX_TRANSFER_BYTES = 4_500_000;
const MAX_IMAGE_DIMENSION = 2400;

function effectiveTheme() {
  const explicitTheme = document.documentElement.dataset.theme;
  if (explicitTheme) return explicitTheme;
  return window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
}

function updateThemeButton() {
  const isDark = effectiveTheme() === 'dark';
  themeLabel.textContent = isDark ? 'Tema terang' : 'Tema gelap';
  themeToggle.setAttribute('aria-label', isDark ? 'Ganti ke tema terang' : 'Ganti ke tema gelap');
  themeToggle.setAttribute('aria-pressed', String(isDark));
}

try {
  const savedTheme = localStorage.getItem('banner-gen-theme');
  if (savedTheme === 'light' || savedTheme === 'dark') document.documentElement.dataset.theme = savedTheme;
} catch {
  // Tema tetap bisa diganti untuk sesi ini jika penyimpanan browser dibatasi.
}
updateThemeButton();

themeToggle.addEventListener('click', () => {
  const nextTheme = effectiveTheme() === 'dark' ? 'light' : 'dark';
  document.documentElement.dataset.theme = nextTheme;
  try {
    localStorage.setItem('banner-gen-theme', nextTheme);
  } catch {
    // Pilihan tema berlaku sampai halaman ditutup.
  }
  updateThemeButton();
});

function syncInputFiles(fieldName) {
  const input = document.getElementById(fieldName);
  const transfer = new DataTransfer();
  for (const entry of filesByField.get(fieldName)) transfer.items.add(entry.file);
  input.files = transfer.files;
}

function clearFieldError(fieldName) {
  const error = document.querySelector(`[data-field-error="${fieldName}"]`);
  if (error) error.textContent = '';
}

function makeMoveButton(label, text, disabled, onClick) {
  const button = document.createElement('button');
  button.className = 'move-button';
  button.type = 'button';
  button.textContent = text;
  button.setAttribute('aria-label', `${label} logo`);
  button.disabled = disabled;
  button.addEventListener('click', onClick);
  return button;
}

function moveLogo(from, to) {
  const logos = filesByField.get('logo');
  if (to < 0 || to >= logos.length) return;
  const [item] = logos.splice(from, 1);
  logos.splice(to, 0, item);
  syncInputFiles('logo');
  renderFiles('logo');
}

function removeFile(fieldName, index) {
  const items = filesByField.get(fieldName);
  URL.revokeObjectURL(items[index].previewUrl);
  items.splice(index, 1);
  syncInputFiles(fieldName);
  renderFiles(fieldName);
}

function renderFiles(fieldName) {
  const list = document.querySelector(`[data-file-list="${fieldName}"]`);
  const items = filesByField.get(fieldName);
  list.replaceChildren();

  items.forEach((entry, index) => {
    const item = document.createElement('div');
    item.className = 'file-item';
    if (fieldName === 'logo') {
      item.draggable = true;
      item.setAttribute('aria-label', `Logo ${index + 1}: ${entry.file.name}`);
    }

    const thumbnail = document.createElement('img');
    thumbnail.className = 'file-thumb';
    thumbnail.src = entry.previewUrl;
    thumbnail.alt = '';
    item.append(thumbnail);

    const name = document.createElement('span');
    name.className = 'file-name';
    name.textContent = fieldName === 'logo' ? `${index + 1}. ${entry.file.name}` : entry.file.name;
    item.append(name);

    const actions = document.createElement('div');
    actions.className = 'file-actions';
    if (fieldName === 'logo') {
      actions.append(makeMoveButton('Naikkan', 'Naik', index === 0, () => moveLogo(index, index - 1)));
      actions.append(makeMoveButton('Turunkan', 'Turun', index === items.length - 1, () => moveLogo(index, index + 1)));
    }
    const remove = document.createElement('button');
    remove.className = 'icon-button';
    remove.type = 'button';
    remove.textContent = '×';
    remove.setAttribute('aria-label', `Hapus ${entry.file.name}`);
    remove.addEventListener('click', () => removeFile(fieldName, index));
    actions.append(remove);
    item.append(actions);

    if (fieldName === 'logo') {
      item.addEventListener('dragstart', (event) => {
        draggedLogoIndex = index;
        item.classList.add('is-dragging');
        event.dataTransfer.effectAllowed = 'move';
      });
      item.addEventListener('dragend', () => {
        draggedLogoIndex = null;
        item.classList.remove('is-dragging');
      });
      item.addEventListener('dragover', (event) => event.preventDefault());
      item.addEventListener('drop', (event) => {
        event.preventDefault();
        if (draggedLogoIndex !== null && draggedLogoIndex !== index) moveLogo(draggedLogoIndex, index);
      });
    }
    list.append(item);
  });
}

function addFiles(fieldName, incomingFiles) {
  const current = filesByField.get(fieldName);
  const isLogo = fieldName === 'logo';
  const limit = isLogo ? 5 : 1;
  const remaining = limit - (isLogo ? current.length : 0);
  const selected = Array.from(incomingFiles).filter((file) => file.type.startsWith('image/'));
  const accepted = selected.slice(0, Math.max(0, remaining));

  if (!isLogo) {
    for (const oldEntry of current) URL.revokeObjectURL(oldEntry.previewUrl);
    current.splice(0, current.length);
  }
  current.push(...accepted.map((file) => ({ file, previewUrl: URL.createObjectURL(file) })));
  syncInputFiles(fieldName);
  renderFiles(fieldName);
  clearFieldError(fieldName);

  const error = document.querySelector(`[data-field-error="${fieldName}"]`);
  if (selected.length !== incomingFiles.length) error.textContent = 'Pilih file gambar yang valid.';
  else if (selected.length > accepted.length) error.textContent = 'Maksimal lima logo.';
  else error.textContent = '';
}

for (const fieldName of fileFields) {
  const input = document.getElementById(fieldName);
  const dropzone = document.querySelector(`[data-dropzone="${fieldName}"]`);
  input.addEventListener('change', () => addFiles(fieldName, input.files));
  for (const eventName of ['dragenter', 'dragover']) {
    dropzone.addEventListener(eventName, (event) => {
      event.preventDefault();
      dropzone.classList.add('is-over');
    });
  }
  for (const eventName of ['dragleave', 'drop']) {
    dropzone.addEventListener(eventName, (event) => {
      event.preventDefault();
      dropzone.classList.remove('is-over');
    });
  }
  dropzone.addEventListener('drop', (event) => addFiles(fieldName, event.dataTransfer.files));
}

function validateRequiredImages() {
  let firstInvalid = null;
  for (const fieldName of ['shot', 'shot1', 'shot2', 'shot3']) {
    const error = document.querySelector(`[data-field-error="${fieldName}"]`);
    if (filesByField.get(fieldName).length === 0) {
      error.textContent = 'Pilih screenshot untuk melanjutkan.';
      firstInvalid ??= document.getElementById(fieldName);
    } else {
      error.textContent = '';
    }
  }
  if (firstInvalid) {
    formStatus.textContent = 'Lengkapi empat screenshot terlebih dahulu.';
    formStatus.classList.add('is-error');
    firstInvalid.focus();
    return false;
  }
  formStatus.textContent = '';
  formStatus.classList.remove('is-error');
  return true;
}

function setSlideState(index, state, message = '') {
  const card = document.querySelector(`[data-slide="${index + 1}"]`);
  const empty = card.querySelector('.slide-empty');
  const image = card.querySelector('img');
  const loading = card.querySelector('.slide-loading');
  const error = card.querySelector('.slide-error');
  const download = card.querySelector('.download-link');
  const status = card.querySelector('[data-slide-status]');
  status.textContent = ({ empty: 'Belum dibuat', loading: 'Memproses', success: 'Selesai', error: 'Gagal' })[state];
  empty.hidden = state !== 'empty';
  loading.hidden = state !== 'loading';
  error.hidden = state !== 'error';
  error.textContent = message;
  if (state !== 'success') {
    image.hidden = true;
    download.hidden = true;
  }
}

async function generateSlide(slide, index) {
  setSlideState(index, 'loading');
  try {
    const data = new FormData();
    let requestBytes = 0;
    for (const fieldName of slide.fields) {
      if (fileFields.includes(fieldName)) {
        for (const entry of filesByField.get(fieldName)) {
          const file = await prepareUpload(entry.file, fieldName === 'logo');
          requestBytes += file.size;
          data.append(fieldName, file, entry.file.name);
        }
      } else {
        const value = form.elements.namedItem(fieldName).value;
        requestBytes += new Blob([value]).size;
        data.append(fieldName, value);
      }
    }
    const background = filesByField.get(slide.background)[0];
    if (background) {
      const file = await prepareUpload(background.file, false);
      requestBytes += file.size;
      data.append('bg', file, background.file.name);
    }

    if (requestBytes > MAX_TRANSFER_BYTES) {
      const message = `Request slide ${index + 1} terlalu besar (${formatBytes(requestBytes)}). Pilih gambar yang lebih kecil.`;
      setSlideState(index, 'error', message);
      return false;
    }

    const response = await fetch(slide.endpoint, { method: 'POST', body: data });
    if (!response.ok) {
      const detail = (await response.text()).trim();
      throw new Error(detail || `Server mengembalikan status ${response.status}.`);
    }
    const result = await response.blob();
    if (result.size > MAX_TRANSFER_BYTES) {
      setSlideState(index, 'error', `Hasil slide ${index + 1} terlalu besar (${formatBytes(result.size)}).`);
      return false;
    }
    const imageUrl = URL.createObjectURL(result);
    const card = document.querySelector(`[data-slide="${index + 1}"]`);
    const image = card.querySelector('img');
    const oldUrl = image.dataset.objectUrl;
    if (oldUrl) URL.revokeObjectURL(oldUrl);
    image.dataset.objectUrl = imageUrl;
    image.src = imageUrl;
    image.hidden = false;
    const download = card.querySelector('.download-link');
    download.href = imageUrl;
    download.hidden = false;
    setSlideState(index, 'success');
    return true;
  } catch (error) {
    setSlideState(index, 'error', error instanceof Error ? error.message : 'Gagal terhubung ke server.');
    return false;
  }
}

function formatBytes(bytes) {
  return `${(bytes / 1_000_000).toFixed(2)} MB`;
}

async function prepareUpload(file, preserveTransparency) {
  if (file.size <= 1_000_000 && (!preserveTransparency || file.type === 'image/png')) return file;
  const bitmap = await createImageBitmap(file);
  const scale = Math.min(1, MAX_IMAGE_DIMENSION / Math.max(bitmap.width, bitmap.height));
  const canvas = document.createElement('canvas');
  canvas.width = Math.max(1, Math.round(bitmap.width * scale));
  canvas.height = Math.max(1, Math.round(bitmap.height * scale));
  canvas.getContext('2d').drawImage(bitmap, 0, 0, canvas.width, canvas.height);
  bitmap.close();
  const type = preserveTransparency ? 'image/png' : 'image/jpeg';
  const quality = preserveTransparency ? undefined : 0.82;
  const blob = await new Promise((resolve) => canvas.toBlob(resolve, type, quality));
  if (!blob) throw new Error(`Gagal mengompres ${file.name}.`);
  return new File([blob], file.name, { type });
}

form.addEventListener('submit', async (event) => {
  event.preventDefault();
  if (generationInProgress || !validateRequiredImages()) return;
  generationInProgress = true;
  generateButton.disabled = true;
  formStatus.textContent = 'Membuat slide satu per satu…';
  formStatus.classList.remove('is-error');

  const results = [];
  for (const [index, slide] of slides.entries()) results.push(await generateSlide(slide, index));

  const failed = results.filter((success) => !success).length;
  formStatus.textContent = failed === 0
    ? 'Ketiga slide siap diunduh.'
    : `${failed} slide gagal dibuat. Periksa pesan pada preview; file tetap tersedia untuk dicoba lagi.`;
  if (failed) formStatus.classList.add('is-error');
  generationInProgress = false;
  generateButton.disabled = false;
});