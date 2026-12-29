(() => {
  const dialog = document.querySelector('[data-media-picker-dialog]');
  if (!dialog) return;

  const grid = dialog.querySelector('[data-media-picker-grid]');
  const status = dialog.querySelector('[data-media-picker-status]');
  const modeLabel = dialog.querySelector('[data-media-picker-mode-label]');
  const uploadForm = dialog.querySelector('[data-media-upload-form]');
  const fileInput = dialog.querySelector('[data-media-file-input]');
  const visibilityInput = dialog.querySelector('[data-media-visibility]');
  const uploadButton = dialog.querySelector('[data-media-upload-button]');
  const dropzone = dialog.querySelector('[data-media-dropzone]');

  let activeField = null;
  let activeInput = null;
  let activeMode = 'url';
  let assets = [];
  let loaded = false;
  let libraryError = '';
  let libraryPromise = null;

  const setStatus = (message = '', isError = false) => {
    status.textContent = message;
    status.classList.toggle('is-error', isError);
  };

  const publicUrlFor = (asset) => {
    if (asset.visibility !== 'public') return null;
    if (asset.publicUrl) {
      // Astro-owned /images paths stay relative so Astro serves its own assets.
      // Backend storage/media paths need the admin (backend) origin when used
      // from a page served by Astro.
      if (asset.publicUrl.startsWith('/storage/') || asset.publicUrl.startsWith('/media/')) {
        return new URL(asset.publicUrl, window.location.origin).href;
      }
      return asset.publicUrl;
    }
    // Legacy public assets may not have a stored URL. Resolve the protected
    // media route against the backend origin, not the Astro frontend origin.
    return new URL(`/media/${asset.id}`, window.location.origin).href;
  };

  const canSelect = (asset) => activeMode === 'id' || asset.visibility === 'public';

  const updatePreview = (field, url, label = '') => {
    if (!field) return;
    const image = field.querySelector('[data-media-preview-image]');
    const empty = field.querySelector('[data-media-preview-empty]');
    if (!image || !empty) return;

    if (url) {
      image.src = url;
      image.hidden = false;
      empty.textContent = label || 'Selected image';
    } else {
      image.removeAttribute('src');
      image.hidden = true;
      empty.textContent = 'No image selected';
    }
  };

  const updatePreviewFromInput = (field) => {
    if (!field) return;
    const input = field.querySelector('[data-media-input]');
    if (!input) return;

    if (field.dataset.mediaMode === 'url') {
      const value = input.value.trim();
      updatePreview(field, value || null, value ? 'Current image' : '');
      return;
    }

    const id = input.value;
    if (!id) {
      updatePreview(field, null);
      return;
    }
    const asset = assets.find((item) => String(item.id) === String(id));
    updatePreview(
      field,
      asset?.previewUrl || null,
      asset ? `Media #${asset.id} · ${asset.visibility}` : `Media #${id} selected`,
    );
  };

  const notifyInput = (input) => {
    input.dispatchEvent(new Event('input', { bubbles: true }));
    input.dispatchEvent(new Event('change', { bubbles: true }));
  };

  const setInputValue = (input, value, label = '') => {
    const stringValue = String(value);
    if (input instanceof HTMLSelectElement) {
      let option = [...input.options].find((item) => item.value === stringValue);
      if (!option && stringValue) {
        option = document.createElement('option');
        option.value = stringValue;
        option.textContent = label || `Media #${stringValue}`;
        input.append(option);
      }
      if (!option && !stringValue && input.options.length > 0) {
        option = document.createElement('option');
        option.value = '';
        option.textContent = 'No image';
        input.prepend(option);
      }
      input.value = stringValue;
    } else {
      input.value = stringValue;
    }
    notifyInput(input);
  };

  const selectAsset = (asset) => {
    if (!activeInput || !activeField) return;
    if (!canSelect(asset)) {
      setStatus('This image is private. Use Public visibility for page, Header, and Footer images.', true);
      return;
    }

    if (activeMode === 'url') {
      const url = publicUrlFor(asset);
      if (!url) return;
      setInputValue(activeInput, url);
      updatePreview(activeField, url, `Media #${asset.id} · Public`);
    } else {
      setInputValue(activeInput, asset.id, `Media #${asset.id} (${asset.visibility})`);
      updatePreview(activeField, asset.previewUrl, `Media #${asset.id} · ${asset.visibility}`);
    }

    setStatus(`Media #${asset.id} selected. Save the form to apply the change.`);
    dialog.close();
  };

  const renderGrid = () => {
    grid.replaceChildren();
    if (libraryError) {
      const message = document.createElement('p');
      message.className = 'text-sm text-red-700';
      message.textContent = libraryError;
      grid.append(message);
      return;
    }
    if (!loaded) {
      const message = document.createElement('p');
      message.className = 'text-sm text-slate-500';
      message.textContent = 'Loading images…';
      grid.append(message);
      return;
    }
    if (assets.length === 0) {
      const message = document.createElement('p');
      message.className = 'text-sm text-slate-500';
      message.textContent = 'No images have been uploaded yet. Drag and drop one above.';
      grid.append(message);
      return;
    }

    assets.forEach((asset) => {
      const card = document.createElement('button');
      card.type = 'button';
      card.className = 'media-picker-card';
      card.disabled = !canSelect(asset);
      card.setAttribute('aria-label', `Media #${asset.id}, ${asset.visibility}${card.disabled ? ', public visibility required' : ''}`);

      if (asset.previewUrl) {
        const image = document.createElement('img');
        image.src = asset.previewUrl;
        image.alt = `Media asset ${asset.id}`;
        image.loading = 'lazy';
        card.append(image);
      } else {
        const placeholder = document.createElement('span');
        placeholder.className = 'media-picker-card-placeholder';
        placeholder.textContent = 'SF';
        card.append(placeholder);
      }

      const title = document.createElement('strong');
      title.textContent = `Media #${asset.id}`;
      card.append(title);

      const meta = document.createElement('span');
      meta.className = 'media-picker-card-meta';
      meta.textContent = `${asset.visibility} · ${asset.mimeType || asset.mime_type || 'image'}`;
      card.append(meta);

      if (card.disabled) {
        const reason = document.createElement('span');
        reason.className = 'media-picker-card-meta';
        reason.textContent = 'Private — make public to use here';
        card.append(reason);
      }

      card.addEventListener('click', () => selectAsset(asset));
      grid.append(card);
    });
  };

  const loadLibrary = (force = false) => {
    if (loaded && !force) {
      renderGrid();
      return Promise.resolve();
    }
    if (libraryPromise && !force) return libraryPromise;

    loaded = false;
    libraryError = '';
    renderGrid();
    libraryPromise = fetch('/admin/media/library', {
      credentials: 'same-origin',
      headers: { Accept: 'application/json' },
    })
      .then(async (response) => {
        if (!response.ok) throw new Error(`Library request failed (${response.status}).`);
        const data = await response.json();
        if (!Array.isArray(data)) throw new Error('The media library returned an invalid response.');
        assets = data;
        loaded = true;
        renderGrid();
        document.querySelectorAll('[data-media-field][data-media-mode="id"]').forEach(updatePreviewFromInput);
      })
      .catch((error) => {
        loaded = false;
        libraryError = error.message || 'The image library could not be loaded.';
        setStatus(libraryError, true);
        renderGrid();
      })
      .finally(() => {
        libraryPromise = null;
      });
    return libraryPromise;
  };

  const openPicker = (button) => {
    activeField = button.closest('[data-media-field]');
    activeInput = activeField?.querySelector('[data-media-input]') || null;
    if (!activeField || !activeInput) return;
    activeMode = activeField.dataset.mediaMode === 'id' ? 'id' : 'url';
    modeLabel.textContent = activeMode === 'url'
      ? 'Choose a public image for this website field, or upload a new public image.'
      : 'Choose any media asset for this field. Private assets remain admin-only and are not exposed by public APIs.';
    visibilityInput.value = 'public';
    visibilityInput.disabled = activeMode === 'url';
    setStatus();
    updatePreviewFromInput(activeField);
    if (!dialog.open) dialog.showModal();
    void loadLibrary();
  };

  const validateFile = (file) => {
    if (!file) return 'Choose an image to upload.';
    if (file.size > 5120 * 1024) return 'The image must be 5 MB or smaller.';
    if (file.type && !file.type.startsWith('image/')) return 'Choose a JPEG, PNG, GIF, BMP, or WebP image.';
    return '';
  };

  document.addEventListener('click', (event) => {
    if (!(event.target instanceof Element)) return;

    const open = event.target.closest('[data-media-picker-open]');
    if (open) {
      event.preventDefault();
      openPicker(open);
      return;
    }

    const clear = event.target.closest('[data-media-clear]');
    if (clear) {
      event.preventDefault();
      const field = clear.closest('[data-media-field]');
      const input = field?.querySelector('[data-media-input]');
      if (!field || !input) return;
      setInputValue(input, '');
      updatePreview(field, null);
      setStatus('Image removed from this field. Save the form to apply the change.');
      return;
    }

    if (event.target.closest('[data-media-picker-close]')) {
      dialog.close();
      return;
    }
    if (event.target.closest('[data-media-picker-reload]')) {
      void loadLibrary(true);
    }
  });

  dialog.addEventListener('click', (event) => {
    if (event.target === dialog) dialog.close();
  });
  dialog.addEventListener('close', () => {
    activeField = null;
    activeInput = null;
    visibilityInput.disabled = false;
  });

  if (dropzone && fileInput) {
    ['dragenter', 'dragover'].forEach((name) => {
      dropzone.addEventListener(name, (event) => {
        event.preventDefault();
        dropzone.classList.add('is-dragging');
      });
    });
    ['dragleave', 'drop'].forEach((name) => {
      dropzone.addEventListener(name, (event) => {
        event.preventDefault();
        dropzone.classList.remove('is-dragging');
      });
    });
    dropzone.addEventListener('drop', (event) => {
      const file = event.dataTransfer?.files?.[0];
      if (!file) return;
      const error = validateFile(file);
      if (error) {
        setStatus(error, true);
        return;
      }
      try {
        const transfer = new DataTransfer();
        transfer.items.add(file);
        fileInput.files = transfer.files;
      } catch {
        fileInput.files = event.dataTransfer.files;
      }
      fileInput.dispatchEvent(new Event('change', { bubbles: true }));
      setStatus(`${file.name} is ready. Click “Upload and use image”.`);
    });
  }

  fileInput?.addEventListener('change', () => {
    const error = validateFile(fileInput.files?.[0]);
    if (error) {
      fileInput.value = '';
      setStatus(error, true);
    } else if (fileInput.files?.[0]) {
      setStatus(`${fileInput.files[0].name} is ready to upload.`);
    }
  });

  uploadForm?.addEventListener('submit', async (event) => {
    event.preventDefault();
    const error = validateFile(fileInput?.files?.[0]);
    if (error) {
      setStatus(error, true);
      return;
    }

    const token = uploadForm.querySelector('input[name="_token"]')?.value
      || document.querySelector('meta[name="csrf-token"]')?.content
      || '';
    const body = new FormData(uploadForm);
    body.set('visibility', activeMode === 'url' ? 'public' : visibilityInput.value);
    if (token) body.set('_token', token);
    uploadButton.disabled = true;
    setStatus('Uploading image…');

    try {
      const headers = { Accept: 'application/json' };
      if (token) headers['X-CSRF-TOKEN'] = token;
      const response = await fetch(uploadForm.action, {
        method: 'POST',
        body,
        credentials: 'same-origin',
        headers,
      });
      const payload = await response.json().catch(() => null);
      if (!response.ok || response.redirected) {
        const messages = payload?.errors ? Object.values(payload.errors).flat() : [];
        throw new Error(messages[0] || payload?.message || 'The image could not be uploaded. Please try again.');
      }
      if (!payload || typeof payload.id !== 'number') {
        throw new Error('The server returned an invalid media response.');
      }

      const asset = payload;
      assets = [asset, ...assets.filter((item) => item.id !== asset.id)];
      loaded = true;
      libraryError = '';
      uploadForm.reset();
      visibilityInput.value = 'public';
      visibilityInput.disabled = activeMode === 'url';
      renderGrid();
      if (canSelect(asset)) {
        selectAsset(asset);
      } else {
        setStatus('Uploaded as private media. Make it public before using it in a page, Header, or Footer image.', true);
      }
    } catch (uploadError) {
      setStatus(uploadError.message || 'The image could not be uploaded. Please try again.', true);
    } finally {
      uploadButton.disabled = false;
    }
  });

  document.querySelectorAll('[data-media-field]').forEach(updatePreviewFromInput);
})();
