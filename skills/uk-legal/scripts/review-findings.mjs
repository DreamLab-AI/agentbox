#!/usr/bin/env node
// review-findings — hold a playbook review's findings to the contract and the method.
//
// A model's review is only usable if every quote it relies on is really in the
// contract, every status is one of the six, suggested language follows the
// rules, and an issues-only review reports issues only. This is the check Mike
// runs server-side before it stores a review; here it runs on the JSON a
// review produces (see ../references/contract-review.md).
//
//   node review-findings.mjs <contract.docx|pdf|md|txt> <findings.json> [--scope full|issues]
//
// Exit 0: clean. Exit 1: violations (listed). Exit 2: usage or unreadable input.

import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { fileToText, normaliseSource, exactMatch } from '../../citation-audit/scripts/citation-audit.mjs';

export const STATUSES = ['not_applicable', 'acceptable', 'needs_review', 'unacceptable', 'missing_required', 'outside_scope'];
export const ISSUE_STATUSES = new Set(['unacceptable', 'missing_required', 'needs_review']);
const NO_EDIT = new Set(['acceptable', 'not_applicable', 'outside_scope']);

/** Validate a review against its contract text. Returns a list of violations, empty when clean. */
export function validateReview(contractText, review, { scope = 'full' } = {}) {
  const v = [];
  const norm = normaliseSource(contractText);
  if (!review || !Array.isArray(review.findings)) return ['findings must be an array under "findings"'];
  if (typeof review.summary !== 'string' || !review.summary.trim()) v.push('summary is missing');
  review.findings.forEach((f, i) => {
    const at = `finding ${i + 1}${f.ruleName ? ` (${f.ruleName})` : ''}`;
    if (!STATUSES.includes(f.status)) { v.push(`${at}: status "${f.status}" is not one of ${STATUSES.join(', ')}`); return; }
    if (scope === 'issues' && !ISSUE_STATUSES.has(f.status)) v.push(`${at}: an issues-only review must not report "${f.status}"`);
    const quote = (f.quote || '').trim();
    if (f.status === 'missing_required') {
      if (quote) v.push(`${at}: missing_required must have an empty quote`);
      if (!f.suggestedText?.trim()) v.push(`${at}: missing_required needs the complete clause to insert in suggestedText`);
      if (f.insertAfter?.trim() && !exactMatch(f.insertAfter, norm).ok) v.push(`${at}: insertAfter is not verbatim contract text: "${f.insertAfter.slice(0, 80)}"`);
    } else if (f.status !== 'not_applicable' && f.status !== 'outside_scope') {
      if (!quote) v.push(`${at}: ${f.status} needs the exact contract text it relies on`);
      else if (!exactMatch(quote, norm).ok) v.push(`${at}: quote is not verbatim contract text: "${quote.slice(0, 80)}"`);
    }
    if (NO_EDIT.has(f.status) && f.suggestedText?.trim()) v.push(`${at}: no suggested edit for ${f.status}`);
    if ((f.status === 'unacceptable' || f.status === 'needs_review') && f.suggestedText?.trim() && f.suggestedText.trim() === quote) v.push(`${at}: suggestedText repeats the quote unchanged`);
    if (!f.analysis?.trim()) v.push(`${at}: analysis is missing`);
  });
  return v;
}

export function main(argv = process.argv.slice(2), io = console) {
  const pos = argv.filter((a, i) => !a.startsWith('--') && argv[i - 1] !== '--scope');
  const si = argv.indexOf('--scope');
  const scope = si >= 0 ? argv[si + 1] : 'full';
  if (pos.length !== 2 || !['full', 'issues'].includes(scope)) { io.error('usage: review-findings.mjs <contract> <findings.json> [--scope full|issues]'); return 2; }
  let text; let review;
  try { text = fileToText(pos[0]); review = JSON.parse(readFileSync(pos[1], 'utf8')); } catch (e) { io.error(`review-findings: ${e.message}`); return 2; }
  const v = validateReview(text, review, { scope });
  if (v.length) { io.log(v.map((x) => `✗ ${x}`).join('\n')); return 1; }
  io.log(`✓ ${review.findings.length} finding(s) hold to the contract and the method`);
  return 0;
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) process.exit(main());
