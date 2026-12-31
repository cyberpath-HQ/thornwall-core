// SPDX-License-Identifier: Elastic-2.0

export function formatReleaseTag(stage: 'alpha' | 'beta' | 'prod', version: string): string {
  if (stage === 'prod') {
    return version;
  }
  return `${stage}-${version}`;
}
