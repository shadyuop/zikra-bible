/** What to show around each Hebrew word. Remembered on this computer. */
export interface View {
  pictures: boolean;
  colours: boolean;
  arabic: boolean;
  sounds: boolean;
}

const KEY = 'view';
const defaults: View = { pictures: true, colours: true, arabic: false, sounds: false };

function saved(): Partial<View> {
  try {
    return JSON.parse(localStorage.getItem(KEY) ?? '{}');
  } catch {
    return {};
  }
}

export const view = $state<View>({ ...defaults, ...saved() });

export function toggle(option: keyof View) {
  view[option] = !view[option];
  localStorage.setItem(KEY, JSON.stringify(view));
}
