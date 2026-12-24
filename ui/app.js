'use strict';

const invoke = window.__TAURI__?.core?.invoke;

const state = {
  tools: [],
  activeId: null,
  query: '',
  collapsed: false,
  pendingDeleteId: null,
};

const $ = (sel) => document.querySelector(sel);

let toastTimer = null;
function showToast(msg) {
  const wrap = $('#toast');
  const text = $('#toastText');
  text.textContent = msg;
  wrap.hidden = false;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => {
    wrap.hidden = true;
  }, 2600);
}

/**
 * 在内存中为加载到 iframe srcdoc 的 HTML 注入轻量桥接脚本（磁盘原 HTML 文件零修改）：
 * 1. 拦截 <a download href="blob:.../data:...">，调起 macOS 原生保存对话框
 * 2. 转发 ⌘B / ⌘K / ⌘O 全局快捷键到宿主窗口
 */
function injectRuntimeBridge(rawHtml) {
  const bridgeScript = `<script>
(function(){
  if (window.__walletInjected) return;
  window.__walletInjected = true;
  const blobStore = new Map();
  const origCreate = URL.createObjectURL.bind(URL);
  URL.createObjectURL = function(obj) {
    const url = origCreate(obj);
    if (obj instanceof Blob) {
      blobStore.set(url, obj);
      setTimeout(() => blobStore.delete(url), 60000);
    }
    return url;
  };

  function arrayBufferToBase64(buf) {
    const bytes = new Uint8Array(buf);
    let bin = '';
    const step = 0x8000;
    for (let i = 0; i < bytes.length; i += step) {
      bin += String.fromCharCode.apply(null, bytes.subarray(i, i + step));
    }
    return btoa(bin);
  }

  async function forwardDownload(anchor) {
    const href = anchor.getAttribute('href') || anchor.href || '';
    const filename = anchor.getAttribute('download') || 'download';
    let blob = blobStore.get(href);
    if (!blob) {
      const resp = await fetch(href);
      blob = await resp.blob();
    }
    const base64 = arrayBufferToBase64(await blob.arrayBuffer());
    window.parent.postMessage({
      __walletBridge: true,
      action: 'download',
      filename,
      base64
    }, '*');
  }

  function isInterceptableAnchor(a) {
    if (!a || !a.hasAttribute('download')) return false;
    const href = a.getAttribute('href') || a.href || '';
    return href.startsWith('blob:') || href.startsWith('data:');
  }

  const origClick = HTMLAnchorElement.prototype.click;
  HTMLAnchorElement.prototype.click = function() {
    if (isInterceptableAnchor(this)) {
      forwardDownload(this).catch(err => console.error('[Wallet download bridge]', err));
      return;
    }
    return origClick.apply(this, arguments);
  };

  document.addEventListener('click', function(e) {
    if (!e.isTrusted) return;
    const a = e.target && e.target.closest ? e.target.closest('a[download]') : null;
    if (isInterceptableAnchor(a)) {
      e.preventDefault();
      forwardDownload(a).catch(err => console.error('[Wallet download bridge]', err));
    }
  }, true);

  document.addEventListener('keydown', function(e) {
    if (!(e.metaKey || e.ctrlKey) || e.altKey || e.shiftKey) return;
    const k = (e.key || '').toLowerCase();
    if (k === 'b') {
      e.preventDefault();
      window.parent.postMessage({ __walletBridge: true, action: 'toggleSidebar' }, '*');
    } else if (k === 'k') {
      e.preventDefault();
      window.parent.postMessage({ __walletBridge: true, action: 'focusSearch' }, '*');
    } else if (k === 'o') {
      e.preventDefault();
      window.parent.postMessage({ __walletBridge: true, action: 'importTool' }, '*');
    }
  });
})();
<\/script>`;

  if (/<head(\s[^>]*)?>/i.test(rawHtml)) {
    return rawHtml.replace(/<head(\s[^>]*)?>/i, (m) => m + bridgeScript);
  }
  if (/<!doctype[^>]*>/i.test(rawHtml)) {
    return rawHtml.replace(/<!doctype[^>]*>/i, (m) => m + bridgeScript);
  }
  return bridgeScript + rawHtml;
}

function escapeHtml(str) {
  return String(str).replace(/[&<>"']/g, (c) => ({
    '&': '&amp;',
    '<': '&lt;',
    '>': '&gt;',
    '"': '&quot;',
    "'": '&#39;',
  }[c]));
}

function monogram(title) {
  const clean = (title || '?').trim();
  return clean ? [...clean][0].toUpperCase() : '?';
}

function padIdx(num) {
  return String(num).padStart(2, '0');
}

function updateFocusTopbar() {
  const idx = state.tools.findIndex((t) => t.id === state.activeId);
  const current = idx >= 0 ? state.tools[idx] : null;
  const idxEl = $('#focusToolIdx');
  const nameEl = $('#focusToolName');

  if (!current) {
    idxEl.textContent = '00';
    nameEl.textContent = 'NONE';
    $('#focusReloadBtn').hidden = true;
    return;
  }

  $('#focusReloadBtn').hidden = false;
  idxEl.textContent = padIdx(idx + 1);
  nameEl.textContent = current.title;
}

function renderSidebar() {
  $('#toolCount').textContent = padIdx(state.tools.length);

  const hasQuery = state.query.length > 0;
  $('#searchKbd').hidden = hasQuery;
  $('#searchClearBtn').hidden = !hasQuery;

  const q = state.query.trim().toLowerCase();
  const indexed = state.tools.map((tool, i) => ({ tool, indexNum: i + 1 }));
  const filtered = q
    ? indexed.filter(({ tool }) =>
        tool.title.toLowerCase().includes(q) ||
        tool.subtitle.toLowerCase().includes(q) ||
        tool.filename.toLowerCase().includes(q)
      )
    : indexed;

  const listEl = $('#toolList');
  if (state.tools.length === 0) {
    listEl.innerHTML = `<div class="no-match">00 / EMPTY ARCHIVE<br/>拖入 .html 文件建立索引</div>`;
    updateFocusTopbar();
    return;
  }
  if (filtered.length === 0) {
    listEl.innerHTML = `<div class="no-match">00 / NO MATCHING ENTRY</div>`;
    updateFocusTopbar();
    return;
  }

  listEl.innerHTML = filtered
    .map(({ tool, indexNum }) => {
      const active = tool.id === state.activeId ? ' active' : '';
      const iconCls = tool.icon ? 'tool-icon has-img' : 'tool-icon';
      const iconHtml = tool.icon
        ? `<img src="${escapeHtml(tool.icon)}" alt="" />`
        : escapeHtml(monogram(tool.title));
      const sub = tool.subtitle || tool.filename;
      return `
        <div class="tool-item${active}" data-id="${escapeHtml(tool.id)}" title="${escapeHtml(tool.title)} · ${escapeHtml(tool.filename)}">
          <span class="tool-idx">${padIdx(indexNum)}</span>
          <div class="${iconCls}">${iconHtml}</div>
          <div class="tool-info">
            <div class="tool-name">${escapeHtml(tool.title)}</div>
            <div class="tool-sub">${escapeHtml(sub)}</div>
          </div>
          <div class="tool-ops">
            <button class="mini-op" data-op="reload" data-id="${escapeHtml(tool.id)}" title="重新加载">↻</button>
            <button class="mini-op del" data-op="delete" data-id="${escapeHtml(tool.id)}" title="移除条目">×</button>
          </div>
        </div>
      `;
    })
    .join('');

  updateFocusTopbar();
}

async function selectTool(id, forceReload = false) {
  if (!id) {
    state.activeId = null;
    $('#toolFrame').hidden = true;
    $('#toolFrame').srcdoc = '';
    $('#emptyState').hidden = false;
    renderSidebar();
    return;
  }
  if (state.activeId === id && !forceReload) return;

  try {
    const rawHtml = await invoke('read_tool_html', { id });
    state.activeId = id;
    $('#emptyState').hidden = true;
    const frame = $('#toolFrame');
    frame.hidden = false;
    frame.srcdoc = injectRuntimeBridge(rawHtml);
    renderSidebar();
    const current = state.tools.find((t) => t.id === id);
    if (current) {
      document.title = `${current.title} — Wallet`;
    }
  } catch (err) {
    showToast(`加载失败：${err}`);
  }
}

async function refreshTools(preferId = null, reloadActive = false) {
  if (!invoke) return;
  try {
    const tools = await invoke('list_tools');
    state.tools = tools;

    let targetId = preferId || state.activeId;
    if (!targetId || !tools.some((t) => t.id === targetId)) {
      targetId = tools.length > 0 ? tools[0].id : null;
    }

    renderSidebar();
    if (targetId) {
      await selectTool(targetId, reloadActive || preferId !== null);
    } else {
      document.title = 'Wallet';
      await selectTool(null);
    }
  } catch (err) {
    showToast(`读取工具目录失败：${err}`);
  }
}

async function handleNativeImport() {
  if (!invoke) return;
  try {
    const importedIds = await invoke('pick_and_import_tools');
    if (importedIds && importedIds.length > 0) {
      await refreshTools(importedIds[0], true);
      showToast(`已归档 ${importedIds.length} 个 HTML 工具`);
    }
  } catch (err) {
    showToast(`导入失败：${err}`);
  }
}

async function handleDroppedFiles(fileList) {
  if (!invoke || !fileList || fileList.length === 0) return;
  const htmlFiles = [...fileList].filter((f) => /\.html?$/i.test(f.name));
  if (htmlFiles.length === 0) {
    showToast('仅支持 .html 或 .htm 单文件');
    return;
  }

  let firstId = null;
  let count = 0;
  for (const file of htmlFiles) {
    const content = await file.text();
    const id = await invoke('import_html_content', {
      filename: file.name,
      content,
    });
    if (!firstId) firstId = id;
    count++;
  }
  await refreshTools(firstId, true);
  showToast(`已归档 ${count} 个 HTML 工具`);
}

/* ---------- 瑞士风确认弹窗 ---------- */
function openDeleteModal(id) {
  const tool = state.tools.find((t) => t.id === id);
  if (!tool) return;
  state.pendingDeleteId = id;
  $('#modalDesc').textContent = `即将从本地工具目录移除「${tool.title}」(${tool.filename})。`;
  $('#confirmModal').hidden = false;
}

function closeDeleteModal() {
  state.pendingDeleteId = null;
  $('#confirmModal').hidden = true;
}

async function confirmDeleteTool() {
  const id = state.pendingDeleteId;
  if (!id || !invoke) {
    closeDeleteModal();
    return;
  }
  const tool = state.tools.find((t) => t.id === id);
  closeDeleteModal();
  try {
    await invoke('delete_tool', { id });
    if (state.activeId === id) {
      state.activeId = null;
    }
    await refreshTools(null, true);
    if (tool) showToast(`已移除「${tool.title}」`);
  } catch (err) {
    showToast(`移除失败：${err}`);
  }
}

function setSidebarCollapsed(collapsed) {
  state.collapsed = collapsed;
  $('#app').classList.toggle('sidebar-collapsed', collapsed);
  $('#focusTopbar').hidden = !collapsed;
  $('#stageDragStrip').hidden = collapsed;
}

function toggleSidebar() {
  setSidebarCollapsed(!state.collapsed);
}

function focusSearch() {
  if (state.collapsed) {
    setSidebarCollapsed(false);
  }
  setTimeout(() => {
    const input = $('#searchInput');
    input.focus();
    input.select();
  }, 40);
}

/* ---------- 事件绑定 ---------- */
$('#collapseBtn').addEventListener('click', toggleSidebar);
$('#expandBtn').addEventListener('click', () => setSidebarCollapsed(false));
$('#focusToolPill').addEventListener('click', () => setSidebarCollapsed(false));

$('#importBtn').addEventListener('click', handleNativeImport);
$('#focusImportBtn').addEventListener('click', handleNativeImport);
$('#emptyImportBtn').addEventListener('click', handleNativeImport);

$('#openDirBtn').addEventListener('click', () => invoke && invoke('open_tools_dir'));
$('#emptyOpenDirBtn').addEventListener('click', () => invoke && invoke('open_tools_dir'));

$('#refreshBtn').addEventListener('click', async () => {
  await refreshTools(state.activeId, true);
  showToast('已同步本地工具索引');
});

$('#focusReloadBtn').addEventListener('click', async () => {
  if (state.activeId) {
    await selectTool(state.activeId, true);
    showToast('已重新加载当前工具');
  }
});

$('#searchInput').addEventListener('input', (e) => {
  state.query = e.target.value;
  renderSidebar();
});

$('#searchInput').addEventListener('keydown', (e) => {
  if (e.key === 'Escape') {
    state.query = '';
    e.target.value = '';
    e.target.blur();
    renderSidebar();
  }
});

$('#searchClearBtn').addEventListener('click', () => {
  state.query = '';
  const input = $('#searchInput');
  input.value = '';
  input.focus();
  renderSidebar();
});

$('#toolList').addEventListener('click', (e) => {
  const opBtn = e.target.closest('button[data-op]');
  if (opBtn) {
    e.stopPropagation();
    const { op, id } = opBtn.dataset;
    if (op === 'reload') {
      selectTool(id, true).then(() => showToast('已重新加载'));
    } else if (op === 'delete') {
      openDeleteModal(id);
    }
    return;
  }
  const item = e.target.closest('.tool-item[data-id]');
  if (item) {
    selectTool(item.dataset.id);
  }
});

$('#modalCancelBtn').addEventListener('click', closeDeleteModal);
$('#modalConfirmBtn').addEventListener('click', confirmDeleteTool);
$('#confirmModal').addEventListener('click', (e) => {
  if (e.target === $('#confirmModal')) closeDeleteModal();
});

/* 侧边栏与空白页拖拽导入 .html */
const sidebarEl = $('#sidebar');
let sbDragDepth = 0;
sidebarEl.addEventListener('dragenter', (e) => {
  e.preventDefault();
  sbDragDepth++;
  $('#dropOverlay').hidden = false;
});
sidebarEl.addEventListener('dragover', (e) => {
  e.preventDefault();
});
sidebarEl.addEventListener('dragleave', () => {
  sbDragDepth = Math.max(0, sbDragDepth - 1);
  if (sbDragDepth === 0) $('#dropOverlay').hidden = true;
});
sidebarEl.addEventListener('drop', (e) => {
  e.preventDefault();
  sbDragDepth = 0;
  $('#dropOverlay').hidden = true;
  handleDroppedFiles(e.dataTransfer.files);
});

const emptyCard = $('#emptyDropCard');
emptyCard.addEventListener('dragover', (e) => {
  e.preventDefault();
  emptyCard.classList.add('drag');
});
emptyCard.addEventListener('dragleave', () => emptyCard.classList.remove('drag'));
emptyCard.addEventListener('drop', (e) => {
  e.preventDefault();
  emptyCard.classList.remove('drag');
  handleDroppedFiles(e.dataTransfer.files);
});

/* 全局键盘快捷键 */
document.addEventListener('keydown', (e) => {
  if (e.key === 'Escape' && !$('#confirmModal').hidden) {
    e.preventDefault();
    closeDeleteModal();
    return;
  }
  if ((e.metaKey || e.ctrlKey) && !e.altKey && !e.shiftKey) {
    const k = (e.key || '').toLowerCase();
    if (k === 'b') {
      e.preventDefault();
      toggleSidebar();
    } else if (k === 'k') {
      e.preventDefault();
      focusSearch();
    } else if (k === 'o') {
      e.preventDefault();
      handleNativeImport();
    }
  }
});

/* 接收 iframe 桥接消息 */
window.addEventListener('message', async (e) => {
  const data = e.data;
  if (!data || !data.__walletBridge) return;
  if (data.action === 'toggleSidebar') {
    toggleSidebar();
  } else if (data.action === 'focusSearch') {
    focusSearch();
  } else if (data.action === 'importTool') {
    handleNativeImport();
  } else if (data.action === 'download' && invoke) {
    try {
      const savedPath = await invoke('save_exported_file', {
        filename: data.filename,
        base64Data: data.base64,
      });
      if (savedPath) {
        showToast(`已导出至 ${savedPath}`);
      }
    } catch (err) {
      showToast(`导出失败：${err}`);
    }
  }
});

/* 平台快捷键与顶栏留白自适应（macOS / Windows / Linux） */
const isMacPlatform = /Mac|iPhone|iPad|iPod/i.test(navigator.platform || navigator.userAgent || '');
if (!isMacPlatform) {
  document.documentElement.classList.add('non-mac');
  const kbd = $('#searchKbd');
  if (kbd) kbd.textContent = 'Ctrl+K';
}

/* 启动加载 */
refreshTools();
