import './style.css';

const form = document.querySelector('#generator-form');
const generateButton = document.querySelector('#generate-button');
const formStatus = document.querySelector('#form-status');
const worker = new Worker(new URL('./worker.js', import.meta.url), { type: 'module' });
let requestId = 0;
const pending = new Map();
worker.addEventListener('message', ({ data }) => {
  const request = pending.get(data.id);
  if (!request) return;
  pending.delete(data.id);
  if (data.error) request.reject(new Error(data.error));
  else request.resolve(new Uint8Array(data.result));
});
const themeToggle = document.querySelector('#theme-toggle');
const themeLabel = document.querySelector('#theme-label');
const slides = [
  { kind: 'slide1', fields: ['shot', 'logo', 'title', 'heading', 'highlight', 'desc'], background: 'bg1' },
  { kind: 'slide2', fields: ['shot'], background: 'bg2' },
  { kind: 'slide3', fields: ['shot1', 'shot2', 'shot3', 'logo'], background: 'bg3' },
];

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
    const entries = Object.fromEntries(await Promise.all(slide.fields.filter((field) => fileFields.includes(field)).map(async (field) => [field, await Promise.all(filesByField.get(field).map(async (entry) => (await prepareUpload(entry.file, field === 'logo')).arrayBuffer()))])));
    const logoBuffers = entries.logo ?? [];
    const logoBytes = new Uint8Array(logoBuffers.reduce((total, bytes) => total + 4 + bytes.byteLength, 0));
    let logoOffset = 0;
    for (const bytes of logoBuffers) {
      logoBytes.set(new Uint8Array(new Uint32Array([bytes.byteLength]).buffer), logoOffset);
      logoOffset += 4;
      logoBytes.set(new Uint8Array(bytes), logoOffset);
      logoOffset += bytes.byteLength;
    }
    const background = filesByField.get(slide.background)[0];
    const payload = { id: ++requestId, kind: slide.kind, shot: entries.shot?.[0], shot1: entries.shot1?.[0], shot2: entries.shot2?.[0], shot3: entries.shot3?.[0], logos: logoBytes.buffer, bg: background ? await (await prepareUpload(background.file, false)).arrayBuffer() : new ArrayBuffer(0) };
    if (slide.kind === 'slide1') Object.assign(payload, { title: form.elements.title.value, heading: form.elements.heading.value, highlight: form.elements.highlight.value, desc: form.elements.desc.value, titleFont: await (await fetch('/assets/Cabin.ttf')).arrayBuffer(), headingFont: await (await fetch('/assets/LibreFranklin-SemiBold.ttf')).arrayBuffer(), descFont: await (await fetch('/assets/LibreFranklin-Medium.ttf')).arrayBuffer() });
    const result = await new Promise((resolve, reject) => {
      pending.set(payload.id, { resolve, reject });
      worker.postMessage(payload, Object.values(payload).filter((value) => value instanceof ArrayBuffer));
    });
    const imageUrl = URL.createObjectURL(new Blob([result], { type: 'image/png' }));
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