// node --test skills/uk-legal/scripts/review-findings.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { validateReview } from './review-findings.mjs';

const CONTRACT = `1. Liability. The Supplier's total liability under this Agreement shall not exceed the fees paid in the twelve months before the claim.
2. Term. This Agreement continues for 24 months from the Effective Date.`;

const ok = { summary: 'Two issues.', findings: [
  { ruleName: 'Liability cap', status: 'unacceptable', quote: "The Supplier’s total liability under this Agreement shall not exceed the fees paid in the twelve months before the claim.", analysis: 'Cap too low.', suggestedText: "The Supplier's total liability under this Agreement shall not exceed 150% of the fees paid in the twelve months before the claim." },
  { ruleName: 'Data protection', status: 'missing_required', quote: '', analysis: 'No Art 28 terms.', suggestedText: '3. Data protection. Each party shall comply with the UK GDPR.', insertAfter: 'from the Effective Date.' },
  { ruleName: 'Term', status: 'acceptable', quote: 'This Agreement continues for 24 months from the Effective Date.', analysis: 'Standard.' },
] };

test('clean review passes; smart apostrophe in a quote is not a difference', () => {
  assert.deepEqual(validateReview(CONTRACT, ok), []);
});

test('invented quote, bad status, edit on an acceptable finding and a bad insertAfter are caught', () => {
  const bad = { summary: 'x', findings: [
    { ruleName: 'Liability cap', status: 'unacceptable', quote: 'liability is unlimited for all claims', analysis: 'a', suggestedText: 'y' },
    { ruleName: 'Term', status: 'fine', quote: '', analysis: 'a' },
    { ruleName: 'Term', status: 'acceptable', quote: 'This Agreement continues for 24 months from the Effective Date.', analysis: 'a', suggestedText: 'change it' },
    { ruleName: 'DP', status: 'missing_required', quote: 'something', analysis: 'a', suggestedText: 'clause', insertAfter: 'not in the contract' },
  ] };
  const v = validateReview(CONTRACT, bad).join('\n');
  assert.match(v, /quote is not verbatim/);
  assert.match(v, /status "fine"/);
  assert.match(v, /no suggested edit for acceptable/);
  assert.match(v, /missing_required must have an empty quote/);
  assert.match(v, /insertAfter is not verbatim/);
});

test('issues-only scope rejects acceptable findings', () => {
  assert.match(validateReview(CONTRACT, ok, { scope: 'issues' }).join('\n'), /issues-only review must not report "acceptable"/);
});
