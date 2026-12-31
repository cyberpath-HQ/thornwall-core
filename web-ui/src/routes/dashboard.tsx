// SPDX-License-Identifier: Elastic-2.0

import { Container, Stack, Text, Title } from '@mantine/core';
import { formatReleaseTag } from '../lib/release';

export function DashboardPage() {
  return (
    <Container size="md" py="xl">
      <Stack gap="md">
        <Title order={1}>Thornwall</Title>
        <Text>
          Web UI bootstrap skeleton. Interface views and brand theming are tracked by the UI
          work packages.
        </Text>
        <Text size="sm" c="dimmed">
          Release line: {formatReleaseTag('alpha', '0.1.0')}
        </Text>
      </Stack>
    </Container>
  );
}
