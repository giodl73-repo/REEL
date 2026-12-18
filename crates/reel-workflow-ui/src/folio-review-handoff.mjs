/* Folio-owned, data-only review envelope. Reader payload validation belongs to the reader. */
export const HANDOFF_SCHEMA = 'folio.review-handoff.v1';
export const HANDOFF_MAX_BYTES = 64 * 1024;
const require = (condition, message = 'Invalid Folio review handoff') => {
  if (!condition) throw new Error(message);
};
const text = value => typeof value === 'string' && Array.from(value).length > 0 &&
  Array.from(value).length <= 10000 && !/[\0\uD800-\uDFFF]/u.test(value);
const object = (value, required, optional = []) => {
  require(value !== null && typeof value === 'object' && !Array.isArray(value));
  require(required.every(key => Object.hasOwn(value, key)) && Object.keys(value).every(key => [...required, ...optional].includes(key)));
};
function limits(value, depth = 0) {
  require(depth <= 24, 'Review handoff nesting is too deep');
  if (value === null || typeof value === 'boolean') return;
  if (typeof value === 'string') return require(value === '' || text(value));
  if (typeof value === 'number') return require(Number.isFinite(value) && Math.abs(value) <= Number.MAX_SAFE_INTEGER);
  require(typeof value === 'object', 'Review handoffs contain JSON data only');
  const prototype = Object.getPrototypeOf(value);
  require(Array.isArray(value) ? prototype === Array.prototype : prototype === Object.prototype || prototype === null,
    'Review handoffs contain plain JSON data only');
  // Wire JSON has only enumerable data properties. Direct API callers must
  // meet the same rule, so hidden toJSON hooks and accessors never run here.
  require(Reflect.ownKeys(value).every(key => {
    if (Array.isArray(value) && key === 'length') return true;
    const descriptor = Object.getOwnPropertyDescriptor(value, key);
    return typeof key === 'string' && descriptor.enumerable && Object.hasOwn(descriptor, 'value');
  }), 'Review handoffs contain JSON data properties only');
  if (Array.isArray(value)) require(value.length <= 512);
  else require(Object.keys(value).length <= 256 && Object.keys(value).every(text));
  for (const child of Object.values(value)) limits(child, depth + 1);
}
function portable(value, libraryId) {
  object(value, ['schema', 'library_id'], ['route', 'browse']);
  require(['folio.link.v1', 'folio.link.v2'].includes(value.schema) && value.library_id === libraryId);
  require(Object.hasOwn(value, 'route') !== Object.hasOwn(value, 'browse'));
  if (Object.hasOwn(value, 'route')) {
    const route = value.route;
    object(route, ['collection', 'kind', 'id'], ['group', 'expectedPin', 'title']);
    require(Object.values(route).every(text));
    if (route.kind === 'entity') require(value.schema === 'folio.link.v2' && Object.hasOwn(route, 'group') && !Object.hasOwn(route, 'expectedPin'));
    else require(!Object.hasOwn(route, 'group'));
  } else {
    const b = value.browse;
    const strings = ['mode', 'view', 'query', 'searchScope', 'filter', 'publisher', 'group', 'title', 'directory', 'localQuery', 'parent'];
    object(b, ['mode', 'view'], [...strings.slice(2), 'searchTarget', 'depth', 'sort', 'layout', 'playable', 'selection', 'discovery', 'page', 'scroll']);
    require(strings.every(key => !Object.hasOwn(b, key) || b[key] === '' || text(b[key])) && text(b.mode) && text(b.view));
    for (const [key, values] of Object.entries({searchTarget: ['current', 'library'], depth: ['direct', 'flat', 'all'], sort: ['catalog', 'title-asc', 'title-desc'], layout: ['cards', 'list']})) {
      require(!Object.hasOwn(b, key) || values.includes(b[key]));
    }
    require(!Object.hasOwn(b, 'playable') || typeof b.playable === 'boolean');
    require(!Object.hasOwn(b, 'page') || Number.isInteger(b.page) && b.page >= 1 && b.page <= 1000000);
    require(!Object.hasOwn(b, 'scroll') || typeof b.scroll === 'number' && b.scroll >= 0 && b.scroll <= 1000000000);
    if (Object.hasOwn(b, 'selection')) {
      require(Array.isArray(b.selection));
      for (const entry of b.selection) { object(entry, ['group', 'id']); require(text(entry.group) && text(entry.id)); }
    }
    if (Object.hasOwn(b, 'discovery')) {
      const d = b.discovery;
      object(d, [], ['language', 'type', 'duration', 'availability']);
      for (const [key, values] of Object.entries({type: ['', 'audio', 'video', 'image', 'document', 'text', 'map', 'link', 'other'], duration: ['', 'under-5', '5-20', '20-60', 'over-60', 'unknown'], availability: ['', 'published', 'missing', 'verified', 'size-checked']})) {
        require(!Object.hasOwn(d, key) || values.includes(d[key]));
      }
      require(!Object.hasOwn(d, 'language') || typeof d.language === 'string' && /^(?:|unknown|[A-Za-z]{2,8}(?:-[A-Za-z0-9]{1,8})*)(?![\s\S])/.test(d.language));
    }
  }
  return value;
}
export function normalizeHandoff(value, libraryId) {
  limits(value);
  object(value, ['schema', 'library_id', 'reader', 'edition', 'mapping_sha256', 'target', 'return_to'], ['browse']);
  require(value.schema === HANDOFF_SCHEMA && text(value.library_id));
  require(libraryId === undefined || value.library_id === libraryId, 'Review handoff belongs to another library');
  require(typeof value.reader === 'string' && /^[a-z][a-z0-9-]{0,63}(?![\s\S])/.test(value.reader));
  require(typeof value.mapping_sha256 === 'string' && /^[a-f0-9]{64}(?![\s\S])/.test(value.mapping_sha256));
  object(value.edition, ['item', 'pin']); object(value.edition.item, ['collection', 'kind', 'id']);
  require(Object.values(value.edition.item).every(text) && value.edition.item.kind !== 'entity' && text(value.edition.pin));
  require(value.target !== null && typeof value.target === 'object' && !Array.isArray(value.target) && Object.keys(value.target).length > 0);
  const route = portable(value.return_to, value.library_id).route;
  if (route && route.kind !== 'entity') require(['collection', 'kind', 'id'].every(key => route[key] === value.edition.item[key]) && route.expectedPin === value.edition.pin, 'Return item does not match the reviewed edition');
  if (Object.hasOwn(value, 'browse')) require(Object.hasOwn(portable(value.browse, value.library_id), 'browse'));
  const encoded = JSON.stringify(value);
  require(new TextEncoder().encode(encoded).length <= HANDOFF_MAX_BYTES, 'Review handoff is too large');
  return JSON.parse(encoded);
}

// JSON.parse alone discards duplicate names. Scan its already-valid input to
// reject duplicates (including escaped spellings) before trusting any identity.
function uniqueKeys(raw) {
  let i = 0;
  const space = () => { while (/\s/.test(raw[i] || '') && i < raw.length) i++; };
  function string() {
    const start = i++;
    while (i < raw.length) {
      const c = raw[i++];
      if (c === '\\') i++;
      else if (c === '"') return JSON.parse(raw.slice(start, i));
    }
  }
  function read(depth = 0) {
    require(depth <= 24, 'Review handoff nesting is too deep'); space();
    const c = raw[i];
    if (c === '"') { string(); return; }
    if (c === '{' || c === '[') {
      i++; space(); const end = c === '{' ? '}' : ']', keys = new Set();
      if (raw[i] !== end) do {
        if (c === '{') { space(); const key = string(); require(!keys.has(key), 'Review handoff has duplicate fields'); keys.add(key); space(); i++; }
        read(depth + 1); space();
        if (raw[i] !== ',') break;
        i++;
      } while (true);
      i++; return;
    }
    while (i < raw.length && !/[\s,\]}]/.test(raw[i])) i++;
  }
  read();
}
export function decodeHandoff(raw, libraryId) {
  require(typeof raw === 'string' || raw instanceof Uint8Array);
  if (typeof raw !== 'string') {
    require(raw.byteLength <= HANDOFF_MAX_BYTES, 'Review handoff is too large');
    raw = new TextDecoder('utf-8', {fatal: true, ignoreBOM: true}).decode(raw);
  }
  require(new TextEncoder().encode(raw).length <= HANDOFF_MAX_BYTES, 'Review handoff is too large');
  const value = JSON.parse(raw); uniqueKeys(raw);
  return normalizeHandoff(value, libraryId);
}
export function encodeHandoff(value, libraryId) {
  return new TextEncoder().encode(JSON.stringify(normalizeHandoff(value, libraryId)));
}
