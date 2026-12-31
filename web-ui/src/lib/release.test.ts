// SPDX-License-Identifier: Elastic-2.0

import { describe, expect, it } from 'vitest';
import { formatReleaseTag } from './release';

describe('formatReleaseTag', () => {
  it('formats alpha and beta tags', () => {
    expect(formatReleaseTag('alpha', '0.1.0')).toBe('alpha-0.1.0');
    expect(formatReleaseTag('beta', '0.1.0')).toBe('beta-0.1.0');
  });

  it('keeps production versions untagged', () => {
    expect(formatReleaseTag('prod', '1.0.0')).toBe('1.0.0');
  });
});
