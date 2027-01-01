import { openPage } from './api';

/** The Google Form that feeds the feedback sheet, with fields for the version and the device. Empty until it exists. */
const FORM = { url: '', version: '', device: '' };

export const hasFeedback = FORM.url !== '';

/** Opens the form with the version and device filled in, where the sender can see and change them. */
export function giveFeedback(): Promise<void> {
  const device = /Android [\d.]+|iPhone|iPad|Windows|Mac/.exec(navigator.userAgent)?.[0] ?? '';
  const filled = new URLSearchParams({ usp: 'pp_url', [FORM.version]: __APP_VERSION__, [FORM.device]: device });
  return openPage(`${FORM.url}?${filled}`);
}
