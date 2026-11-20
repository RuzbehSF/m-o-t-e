export interface BrowserAudioMetadata {
  title?: string;
  artist?: string;
  album?: string;
  artwork?: Blob;
}

const MAX_TAG_BYTES = 8 * 1024 * 1024;

export function sanitizeTagText(value: string | null | undefined): string | undefined {
  if (!value) return undefined;
  let clean = value.replace(/\0/g, '').trim();
  if (!clean) return undefined;

  // If the whole string is a domain/URL or telegram handle (e.g. www.bia2music.ws, bia2music.com, @channel)
  const isUrlOrDomain = /^(?:https?:\/\/)?(?:www\.)?[a-z0-9_.-]+\.(?:com|ws|ir|net|org|co|biz|info|tv|me|club|online|site|xyz|app|io|fm)(?:\/[^\s]*)?$/i;
  const isSocialHandle = /^(?:[?•●\-_/|]*\s*)?(?:@|t\.me\/)[\w_.-]+$/i;
  const isGenericGarbage = /^(?:unknown|unknown genre|\?|untitled)$/i;
  if (isUrlOrDomain.test(clean) || isSocialHandle.test(clean) || isGenericGarbage.test(clean)) {
    return undefined;
  }

  // Strip embedded website tags like [www.site.com] or (www.site.com)
  clean = clean.replace(/\[\s*(?:https?:\/\/)?(?:www\.)?[a-z0-9_.-]+\.[a-z]{2,6}[^\]]*\]/gi, '').trim();
  clean = clean.replace(/\(\s*(?:https?:\/\/)?(?:www\.)?[a-z0-9_.-]+\.[a-z]{2,6}[^)]*\)/gi, '').trim();

  // Strip inline telegram handle or channel references e.g. " • @owji_rap", " ● @channel", " - @archive", " @channel"
  clean = clean.replace(/(?:[\s\-_–—•●|·/?]+\s*)?(?:@|t\.me\/)[\w_.-]+/gi, '').trim();

  // Strip inline websites and music download domain spam e.g. " - roadmusic.ir", " SolAhang.Com", " uahang.ir", " Bia2Music.com"
  clean = clean.replace(/(?:[\s\-_–—•●|·/?]+\s*)?(?:https?:\/\/)?(?:www\.)?[a-z0-9_.-]+\.(?:com|ws|ir|net|org|co|biz|info|tv|me|club|online|site|xyz|app|io|fm)(?:\/[^\s]*)?/gi, '').trim();

  // Strip leading or trailing orphan symbols left over (e.g. "? ", " - ", " • ")
  clean = clean.replace(/^[\s\-_–—•●|·/?]+|[\s\-_–—•●|·/?]+$/g, '').trim();

  return clean || undefined;
}

function cleanText(value: string) {
  return value.replace(/\0/g, '').trim();
}

function imageBlob(bytes: Uint8Array, mime: string) {
  const copy = bytes.slice();
  return new Blob([copy.buffer as ArrayBuffer], { type: mime });
}

function decodeText(bytes: Uint8Array) {
  if (!bytes.length) return '';
  const encoding = bytes[0];
  const payload = bytes.subarray(1);
  try {
    if (encoding === 1) return cleanText(new TextDecoder('utf-16').decode(payload));
    if (encoding === 2) return cleanText(new TextDecoder('utf-16be').decode(payload));
    if (encoding === 3) return cleanText(new TextDecoder('utf-8').decode(payload));
    return cleanText(new TextDecoder('windows-1252').decode(payload));
  } catch {
    return cleanText(new TextDecoder().decode(payload));
  }
}

function syncSafeInteger(bytes: Uint8Array, offset: number) {
  return ((bytes[offset] & 0x7f) << 21) | ((bytes[offset + 1] & 0x7f) << 14) |
    ((bytes[offset + 2] & 0x7f) << 7) | (bytes[offset + 3] & 0x7f);
}

function integer24(bytes: Uint8Array, offset: number) {
  return (bytes[offset] << 16) | (bytes[offset + 1] << 8) | bytes[offset + 2];
}

function removeUnsynchronisation(bytes: Uint8Array) {
  const output = new Uint8Array(bytes.length);
  let write = 0;
  for (let index = 0; index < bytes.length; index++) {
    output[write++] = bytes[index];
    if (bytes[index] === 0xff && bytes[index + 1] === 0x00) index++;
  }
  return output.subarray(0, write);
}

function findEncodedTerminator(bytes: Uint8Array, start: number, encoding: number) {
  if (encoding === 1 || encoding === 2) {
    for (let index = start; index + 1 < bytes.length; index += 2) {
      if (bytes[index] === 0 && bytes[index + 1] === 0) return index + 2;
    }
  } else {
    const terminator = bytes.indexOf(0, start);
    if (terminator >= 0) return terminator + 1;
  }
  return bytes.length;
}

function parseId3Picture(data: Uint8Array, version: number): Blob | undefined {
  if (data.length < 5) return;
  const encoding = data[0];
  let cursor = 1;
  let mime = 'image/jpeg';
  if (version === 2) {
    const format = new TextDecoder('ascii').decode(data.subarray(cursor, cursor + 3)).toUpperCase();
    mime = format === 'PNG' ? 'image/png' : 'image/jpeg';
    cursor += 3;
  } else {
    const mimeEnd = data.indexOf(0, cursor);
    if (mimeEnd < 0) return;
    mime = cleanText(new TextDecoder('ascii').decode(data.subarray(cursor, mimeEnd))) || mime;
    cursor = mimeEnd + 1;
  }
  cursor += 1; // Picture type.
  cursor = findEncodedTerminator(data, cursor, encoding);
  if (cursor >= data.length) return;
  const image = data.subarray(cursor);
  if (!image.length) return;
  return imageBlob(image, mime.startsWith('image/') ? mime : 'image/jpeg');
}

function parseId3(bytes: Uint8Array): BrowserAudioMetadata {
  const result: BrowserAudioMetadata = {};
  if (bytes.length < 10 || new TextDecoder('ascii').decode(bytes.subarray(0, 3)) !== 'ID3') return result;
  const version = bytes[3];
  if (version < 2 || version > 4) return result;
  const tagLength = Math.min(syncSafeInteger(bytes, 6), bytes.length - 10);
  if (tagLength <= 0) return result;
  let tag = bytes.subarray(10, 10 + tagLength);
  if (bytes[5] & 0x80) tag = removeUnsynchronisation(tag);
  let cursor = 0;
  if (bytes[5] & 0x40) {
    const extendedSize = version === 4 ? syncSafeInteger(tag, 0) :
      ((tag[0] << 24) | (tag[1] << 16) | (tag[2] << 8) | tag[3]);
    cursor = Math.min(tag.length, (version === 4 ? 0 : 4) + Math.max(0, extendedSize));
  }
  const frameHeaderLength = version === 2 ? 6 : 10;
  while (cursor + frameHeaderLength <= tag.length) {
    const idLength = version === 2 ? 3 : 4;
    const frameId = new TextDecoder('ascii').decode(tag.subarray(cursor, cursor + idLength));
    if (!frameId.trim() || frameId.charCodeAt(0) === 0) break;
    const sizeOffset = cursor + idLength;
    const frameSize = version === 2 ? integer24(tag, sizeOffset) : version === 4
      ? syncSafeInteger(tag, sizeOffset)
      : ((tag[sizeOffset] << 24) | (tag[sizeOffset + 1] << 16) | (tag[sizeOffset + 2] << 8) | tag[sizeOffset + 3]);
    const frameStart = cursor + frameHeaderLength;
    const frameEnd = Math.min(tag.length, frameStart + Math.max(0, frameSize));
    if (frameSize <= 0 || frameEnd <= frameStart) break;
    const frame = tag.subarray(frameStart, frameEnd);
    if (['TIT2', 'TT2'].includes(frameId) && !result.title) result.title = decodeText(frame);
    else if (['TPE1', 'TP1'].includes(frameId) && !result.artist) result.artist = decodeText(frame);
    else if (['TALB', 'TAL'].includes(frameId) && !result.album) result.album = decodeText(frame);
    else if (['APIC', 'PIC'].includes(frameId) && !result.artwork) result.artwork = parseId3Picture(frame, version);
    cursor = frameEnd;
  }
  return result;
}

function littleEndian32(bytes: Uint8Array, offset: number) {
  return (bytes[offset] | (bytes[offset + 1] << 8) | (bytes[offset + 2] << 16) | (bytes[offset + 3] << 24)) >>> 0;
}

function bigEndian32(bytes: Uint8Array, offset: number) {
  return ((bytes[offset] << 24) | (bytes[offset + 1] << 16) | (bytes[offset + 2] << 8) | bytes[offset + 3]) >>> 0;
}

function parseVorbisComments(data: Uint8Array): BrowserAudioMetadata {
  const fields: BrowserAudioMetadata = {};
  let coverArtMime = '';
  if (data.length < 8) return fields;
  let cursor = 0;
  const vendorLength = littleEndian32(data, cursor);
  cursor += 4 + vendorLength;
  if (cursor + 4 > data.length) return fields;
  const count = Math.min(littleEndian32(data, cursor), 10000);
  cursor += 4;
  for (let index = 0; index < count && cursor + 4 <= data.length; index++) {
    const length = littleEndian32(data, cursor);
    cursor += 4;
    if (length > data.length - cursor) break;
    const entry = new TextDecoder('utf-8').decode(data.subarray(cursor, cursor + length));
    cursor += length;
    const separator = entry.indexOf('=');
    if (separator < 1) continue;
    const key = entry.slice(0, separator).toUpperCase();
    const value = cleanText(entry.slice(separator + 1));
    if (key === 'TITLE') fields.title ??= value;
    else if (key === 'ARTIST') fields.artist ??= value;
    else if (key === 'ALBUM') fields.album ??= value;
    else if (key === 'COVERARTMIME') coverArtMime = value;
    if (key === 'METADATA_BLOCK_PICTURE') {
      try {
        const pictureBytes = Uint8Array.from(atob(value), character => character.charCodeAt(0));
        fields.artwork ??= parseFlacPicture(pictureBytes);
      } catch { /* Ignore malformed optional artwork. */ }
    } else if (key === 'COVERART' && !fields.artwork) {
      try {
        const image = Uint8Array.from(atob(value), character => character.charCodeAt(0));
        const mime = coverArtMime.startsWith('image/') ? coverArtMime : 'image/jpeg';
        fields.artwork = imageBlob(image, mime);
      } catch { /* Ignore malformed optional artwork. */ }
    }
  }
  return fields;
}

function parseFlacPicture(bytes: Uint8Array): Blob | undefined {
  if (bytes.length < 32) return;
  let cursor = 4; // Picture type.
  const mimeLength = bigEndian32(bytes, cursor); cursor += 4;
  if (mimeLength > bytes.length - cursor) return;
  const mime = new TextDecoder('utf-8').decode(bytes.subarray(cursor, cursor + mimeLength)); cursor += mimeLength;
  const descriptionLength = bigEndian32(bytes, cursor); cursor += 4 + descriptionLength;
  if (cursor + 20 > bytes.length) return;
  cursor += 16; // Width, height, color depth, indexed colors.
  const imageLength = bigEndian32(bytes, cursor); cursor += 4;
  if (imageLength <= 0 || imageLength > bytes.length - cursor) return;
  return imageBlob(bytes.subarray(cursor, cursor + imageLength), mime.startsWith('image/') ? mime : 'image/jpeg');
}

function parseFlac(bytes: Uint8Array): BrowserAudioMetadata {
  const result: BrowserAudioMetadata = {};
  if (bytes.length < 8 || new TextDecoder('ascii').decode(bytes.subarray(0, 4)) !== 'fLaC') return result;
  let cursor = 4;
  while (cursor + 4 <= bytes.length) {
    const header = bytes[cursor];
    const blockType = header & 0x7f;
    const length = integer24(bytes, cursor + 1);
    const start = cursor + 4;
    const end = start + length;
    if (end > bytes.length) break;
    const block = bytes.subarray(start, end);
    if (blockType === 4) {
      const fields = parseVorbisComments(block);
      result.title ??= fields.title;
      result.artist ??= fields.artist;
      result.album ??= fields.album;
      result.artwork ??= fields.artwork;
    } else if (blockType === 6 && !result.artwork) {
      result.artwork = parseFlacPicture(block);
    }
    cursor = end;
    if (header & 0x80) break;
  }
  return result;
}

function fourcc(bytes: Uint8Array, offset: number) {
  return String.fromCharCode(bytes[offset], bytes[offset + 1], bytes[offset + 2], bytes[offset + 3]);
}

function atomSize(bytes: Uint8Array, offset: number, limit: number) {
  if (offset + 8 > limit) return null;
  const size32 = bigEndian32(bytes, offset);
  if (size32 === 1) {
    if (offset + 16 > limit) return null;
    const size = bigEndian32(bytes, offset + 8) * 0x1_0000_0000 + bigEndian32(bytes, offset + 12);
    return Number.isSafeInteger(size) && size >= 16 ? size : null;
  }
  if (size32 === 0) return limit - offset;
  return size32 >= 8 ? size32 : null;
}

function parseMp4Metadata(bytes: Uint8Array): BrowserAudioMetadata {
  const result: BrowserAudioMetadata = {};
  for (let marker = 4; marker + 8 <= bytes.length; marker++) {
    if (fourcc(bytes, marker) !== 'ilst') continue;
    const atomStart = marker - 4;
    const size = atomSize(bytes, atomStart, bytes.length);
    if (!size || atomStart + size > bytes.length) continue;
    let cursor = atomStart + 8;
    const end = atomStart + size;
    while (cursor + 8 <= end) {
      const itemSize = atomSize(bytes, cursor, end);
      if (!itemSize || cursor + itemSize > end) break;
      const itemType = fourcc(bytes, cursor + 4);
      let dataCursor = cursor + 8;
      const itemEnd = cursor + itemSize;
      while (dataCursor + 16 <= itemEnd) {
        const dataSize = atomSize(bytes, dataCursor, itemEnd);
        if (!dataSize || dataCursor + dataSize > itemEnd) break;
        if (fourcc(bytes, dataCursor + 4) === 'data') {
          const dataType = bigEndian32(bytes, dataCursor + 8) & 0x00ffffff;
          const valueStart = dataCursor + 16;
          const value = bytes.subarray(valueStart, dataCursor + dataSize);
          if (itemType === '\xa9nam' && !result.title) result.title = cleanText(new TextDecoder('utf-8').decode(value));
          else if (itemType === '\xa9ART' && !result.artist) result.artist = cleanText(new TextDecoder('utf-8').decode(value));
          else if (itemType === '\xa9alb' && !result.album) result.album = cleanText(new TextDecoder('utf-8').decode(value));
          else if (itemType === 'covr' && !result.artwork && value.length) {
            const mime = dataType === 14 ? 'image/png' : dataType === 13 ? 'image/jpeg' :
              value[0] === 0x89 ? 'image/png' : 'image/jpeg';
            result.artwork = imageBlob(value, mime);
          }
        }
        dataCursor += dataSize;
      }
      cursor += itemSize;
    }
    if (result.title || result.artist || result.album || result.artwork) return result;
  }
  return result;
}

function parseWaveInfo(bytes: Uint8Array): BrowserAudioMetadata {
  const result: BrowserAudioMetadata = {};
  if (bytes.length < 12 || fourcc(bytes, 0) !== 'RIFF' || fourcc(bytes, 8) !== 'WAVE') return result;
  let cursor = 12;
  while (cursor + 8 <= bytes.length) {
    const chunkId = fourcc(bytes, cursor);
    const length = littleEndian32(bytes, cursor + 4);
    const start = cursor + 8;
    const end = start + length;
    if (end > bytes.length) break;
    if (chunkId === 'ID3 ' && !result.artwork) {
      const id3 = parseId3(bytes.subarray(start, end));
      result.title ??= id3.title;
      result.artist ??= id3.artist;
      result.album ??= id3.album;
      result.artwork ??= id3.artwork;
    } else if (chunkId === 'LIST' && length >= 4 && fourcc(bytes, start) === 'INFO') {
      let entry = start + 4;
      while (entry + 8 <= end) {
        const id = fourcc(bytes, entry);
        const entryLength = littleEndian32(bytes, entry + 4);
        const valueStart = entry + 8;
        if (valueStart + entryLength > end) break;
        const value = cleanText(new TextDecoder('windows-1252').decode(bytes.subarray(valueStart, valueStart + entryLength)));
        if (id === 'INAM') result.title ??= value;
        else if (id === 'IART') result.artist ??= value;
        else if (id === 'IPRD') result.album ??= value;
        entry = valueStart + entryLength + (entryLength % 2);
      }
    }
    cursor = end + (length % 2);
  }
  return result;
}

function parseOggMetadata(bytes: Uint8Array, isOpus: boolean): BrowserAudioMetadata {
  let cursor = 0;
  let packetNumber = 0;
  let packetChunks: Uint8Array[] = [];
  let packetLength = 0;
  while (cursor + 27 <= bytes.length) {
    if (fourcc(bytes, cursor) !== 'OggS') {
      cursor++;
      continue;
    }
    const segmentCount = bytes[cursor + 26];
    const tableStart = cursor + 27;
    const bodyStart = tableStart + segmentCount;
    if (bodyStart > bytes.length) break;
    let bodyCursor = bodyStart;
    for (let segment = 0; segment < segmentCount; segment++) {
      const segmentLength = bytes[tableStart + segment];
      if (bodyCursor + segmentLength > bytes.length) return {};
      packetChunks.push(bytes.subarray(bodyCursor, bodyCursor + segmentLength));
      packetLength += segmentLength;
      bodyCursor += segmentLength;
      if (segmentLength < 255) {
        const packet = new Uint8Array(packetLength);
        let packetOffset = 0;
        for (const chunk of packetChunks) {
          packet.set(chunk, packetOffset);
          packetOffset += chunk.length;
        }
        if (packetNumber === 1) {
          const prefix = isOpus ? 'OpusTags' : '\x03vorbis';
          const prefixBytes = new TextEncoder().encode(prefix);
          if (packet.length >= prefixBytes.length && prefixBytes.every((value, index) => packet[index] === value)) {
            return parseVorbisComments(packet.subarray(prefixBytes.length));
          }
          return {};
        }
        packetNumber++;
        packetChunks = [];
        packetLength = 0;
      }
    }
    cursor = bodyCursor;
  }
  return {};
}

function parseId3v1(bytes: Uint8Array): BrowserAudioMetadata {
  if (bytes.length < 128 || new TextDecoder('ascii').decode(bytes.subarray(0, 3)) !== 'TAG') return {};
  const decode = (start: number, length: number) => cleanText(new TextDecoder('windows-1252').decode(bytes.subarray(start, start + length)));
  return { title: decode(3, 30), artist: decode(33, 30), album: decode(63, 30) };
}

function parseFilename(fileName: string) {
  const hasDownloadSuffix = /[._ -](?:musicdel|musicdl|telegram|whatsapp)(?:[._ -]\d{2,4})?$/i.test(fileName.replace(/\.[^.]+$/, ''));
  const base = fileName.replace(/\.[^.]+$/, '')
    .replace(/[._ -](?:musicdel|musicdl|telegram|whatsapp)(?:[._ -]\d{2,4})?$/i, '')
    .replace(/\s*[([](?:\d{2,3}\s*kbps|\d{2,3}k|320|128)[)\]]\s*$/i, '')
    .replace(/[_]+/g, ' ')
    .trim();
  const artistTitle = base.match(/^(.+?)\s+[-–—]\s+(.+)$/) ?? base.match(/^(.{2,48}?)\s*[-–—]\s+(.+)$/);
  if (artistTitle) return { artist: cleanText(artistTitle[1]), title: cleanText(artistTitle[2]) };
  const compactDash = hasDownloadSuffix ? base.match(/^(.{2,40}?)\s*[-–—]\s*([^-–—].{1,})$/) : null;
  if (compactDash && !compactDash[2].match(/^(?:\d{2,4}|mp3|m4a)$/i)) {
    return { artist: cleanText(compactDash[1]), title: cleanText(compactDash[2]) };
  }
  return { title: cleanText(base) };
}

export async function readBrowserAudioMetadata(file: File): Promise<BrowserAudioMetadata> {
  const extension = file.name.split('.').pop()?.toLowerCase();
  let tags: BrowserAudioMetadata = {};
  if (extension === 'mp3' || extension === 'aac') {
    const header = new Uint8Array(await file.slice(0, 10).arrayBuffer());
    const declaredSize = header.length >= 10 && new TextDecoder('ascii').decode(header.subarray(0, 3)) === 'ID3'
      ? syncSafeInteger(header, 6)
      : 0;
    const tagBytes = Math.min(file.size, MAX_TAG_BYTES, 10 + declaredSize);
    const head = new Uint8Array(await file.slice(0, tagBytes).arrayBuffer());
    tags = parseId3(head);
    if (extension === 'mp3' && (!tags.title || !tags.artist || !tags.album)) {
      const tail = new Uint8Array(await file.slice(Math.max(0, file.size - 128), file.size).arrayBuffer());
      const id3v1 = parseId3v1(tail);
      tags = { title: tags.title || id3v1.title, artist: tags.artist || id3v1.artist, album: tags.album || id3v1.album, artwork: tags.artwork };
    }
  } else if (extension === 'flac') {
    const head = new Uint8Array(await file.slice(0, Math.min(file.size, MAX_TAG_BYTES)).arrayBuffer());
    tags = parseFlac(head);
  } else if (extension === 'm4a' || extension === 'mp4') {
    const head = new Uint8Array(await file.slice(0, Math.min(file.size, MAX_TAG_BYTES)).arrayBuffer());
    tags = parseMp4Metadata(head);
    if (file.size > MAX_TAG_BYTES && !(tags.title || tags.artist || tags.album || tags.artwork)) {
      const tail = new Uint8Array(await file.slice(Math.max(0, file.size - MAX_TAG_BYTES), file.size).arrayBuffer());
      tags = parseMp4Metadata(tail);
    }
  } else if (extension === 'ogg' || extension === 'opus') {
    const head = new Uint8Array(await file.slice(0, Math.min(file.size, MAX_TAG_BYTES)).arrayBuffer());
    tags = parseOggMetadata(head, extension === 'opus');
  } else if (extension === 'wav') {
    const head = new Uint8Array(await file.slice(0, Math.min(file.size, MAX_TAG_BYTES)).arrayBuffer());
    tags = parseWaveInfo(head);
  }
  const filename = parseFilename(file.name);
  const filenameTitle = filename.title || file.name.replace(/\.[^.]+$/, '');
  const title = sanitizeTagText(tags.title) || sanitizeTagText(filenameTitle) || 'Untitled track';
  const artist = sanitizeTagText(tags.artist) || sanitizeTagText(filename.artist);
  const album = sanitizeTagText(tags.album);
  return {
    title,
    artist,
    album,
    artwork: tags.artwork,
  };
}
