import { api, on, type Info } from './api';
import { messages, type Key } from './i18n';

// The app's state and settings, kept fresh in every window.
let current = $state<Info>(null as unknown as Info);
let dark = $state(false);

export const app = {
  get info() {
    return current;
  },
  get dark() {
    return dark;
  },
};

/** A text in the language set. */
export const t = (key: Key) => messages[current.lang][key];

const darkMode = matchMedia('(prefers-color-scheme: dark)');

function apply(i: Info) {
  current = i;
  dark = i.settings.theme === 'system' ? darkMode.matches : i.settings.theme === 'dark';
  document.documentElement.dataset.theme = dark ? 'dark' : 'light';
  document.documentElement.lang = i.lang;
}

export async function startInfo() {
  on({ info: apply });
  darkMode.addEventListener('change', () => current && apply(current));
  apply(await api.info());
}
