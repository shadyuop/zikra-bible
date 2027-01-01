import { openPage } from './api';

/** The Google Form that feeds the feedback sheet, and its fields for the version and the device. */
const FORM = {
  url: 'https://docs.google.com/forms/d/e/1FAIpQLSeYuNbbH8yssMFnk1kLQgaVAGiODFKbALLUmZeGsLKvVX-W6Q/viewform',
  version: 'entry.1859917860',
  device: 'entry.657288317',
};

/** Opens the form with the version and device filled in, where the sender can see and change them. */
export function giveFeedback(): Promise<void> {
  const device = /Android [\d.]+|iPhone|iPad|Windows|Mac/.exec(navigator.userAgent)?.[0] ?? '';
  const filled = new URLSearchParams({ usp: 'pp_url', [FORM.version]: __APP_VERSION__, [FORM.device]: device });
  return openPage(`${FORM.url}?${filled}`);
}
