// The CLIP tokenizer (byte-level BPE) that splits the prompts for the text encoders of SDXL, so the Upscale studio can
// count the tokens of the caption and the positive prompt exactly and show which words are cut off. Both encoders of
// SUPIR use the same merges and read 77 tokens: start, 75 of the text, end. The merges come from the SUPIR folder
// (supir_clip_merges); without them the count is an estimate.

const PATTERN = /<\|startoftext\|>|<\|endoftext\|>|'s|'t|'re|'ve|'m|'ll|'d|[\p{L}]+|[\p{N}]|[^\s\p{L}\p{N}]+/giu;
const MERGE_COUNT = 48894;

let ranks: Map<string, number> | null = null;
const cache = new Map<string, number>();
const BYTE_CHARS = byteChars();

// Bytes as printable characters, as in the vocabulary of CLIP (GPT-2 byte encoder).
function byteChars(): string[] {
  const printable: number[] = [];
  for (let b = 0x21; b <= 0x7e; b++) printable.push(b);
  for (let b = 0xa1; b <= 0xac; b++) printable.push(b);
  for (let b = 0xae; b <= 0xff; b++) printable.push(b);
  const chars: string[] = new Array(256);
  let extra = 0;
  for (let b = 0; b < 256; b++) {
    chars[b] = String.fromCharCode(printable.includes(b) ? b : 256 + extra++);
  }
  return chars;
}

/** Loads the merges (merges.txt of the CLIP tokenizer; the first line is a header). */
export function loadClipMerges(text: string): boolean {
  const lines = text.split(/\r?\n/).slice(1, MERGE_COUNT + 1);
  if (lines.length < 1000) return false;
  ranks = new Map(lines.map((line, index) => [line, index]));
  cache.clear();
  return true;
}

export function clipTokenizerReady(): boolean {
  return ranks !== null;
}

// The number of BPE tokens of one piece of text (a word, a number digit or a run of punctuation).
function bpeCount(piece: string): number {
  const cached = cache.get(piece);
  if (cached !== undefined) return cached;
  const word = Array.from(new TextEncoder().encode(piece), (b) => BYTE_CHARS[b]);
  word[word.length - 1] += '</w>';
  while (word.length > 1 && ranks) {
    let best = -1;
    let bestRank = Infinity;
    for (let i = 0; i < word.length - 1; i++) {
      const rank = ranks.get(`${word[i]} ${word[i + 1]}`);
      if (rank !== undefined && rank < bestRank) {
        bestRank = rank;
        best = i;
      }
    }
    if (best < 0) break;
    const first = word[best];
    const second = word[best + 1];
    // merge every occurrence of the pair, left to right
    for (let i = 0; i < word.length - 1; i++) {
      if (word[i] === first && word[i + 1] === second) word.splice(i, 2, first + second);
    }
  }
  if (cache.size > 5000) cache.clear();
  cache.set(piece, word.length);
  return word.length;
}

// Rough count when the merges are not loaded: common English words are one token, long or rare ones several.
function estimateCount(piece: string): number {
  return /^\p{L}+$/u.test(piece) && piece.length > 9 ? Math.ceil(piece.length / 6) : 1;
}

export type ClipCount = { tokens: number; exact: boolean; cutAt: number };

/**
 * Tokens of the text and where the text encoders stop reading it: `cutAt` is the index in `text` of the first piece
 * that does not fit in `limit` tokens (-1 when everything fits).
 */
export function countClipTokens(text: string, limit = 75): ClipCount {
  const exact = ranks !== null;
  let tokens = 0;
  let cutAt = -1;
  for (const match of text.matchAll(PATTERN)) {
    const piece = match[0].toLowerCase();
    tokens += exact ? bpeCount(piece) : estimateCount(piece);
    if (cutAt < 0 && tokens > limit) cutAt = match.index ?? -1;
  }
  return { tokens, exact, cutAt };
}
