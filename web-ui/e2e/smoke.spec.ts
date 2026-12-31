// SPDX-License-Identifier: Elastic-2.0

import { expect, test } from '@playwright/test';

test('renders the bootstrap page', async ({ page }) => {
  await page.goto('/');
  await expect(page.getByRole('heading', { name: 'Thornwall' })).toBeVisible();
});
