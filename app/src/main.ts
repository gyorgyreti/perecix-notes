import { mount } from 'svelte';
import 'perecix-common/base.css';
import TabStrip from 'perecix-common/TabStrip.svelte';
import { startInfo } from './lib/info.svelte';
import Main from './views/Main.svelte';
import Note from './views/Note.svelte';
import Tab from './views/Tab.svelte';
import TabPanel from './views/TabPanel.svelte';

const [view, ...rest] = location.hash.replace(/^#/, '').split('/');
const target = document.getElementById('app')!;
document.body.dataset.view = view;

// We draw first when the language and the theme are known, so that it does not flash in another language.
startInfo().then(async () => {
  if (view === 'note') mount(Note, { target, props: { id: rest[0] } });
  else if (view === 'phone') mount((await import('./phone/Phone.svelte')).default, { target });
  else if (view === 'tab') mount(Tab, { target });
  else if (view === 'tab-panel') mount(TabPanel, { target });
  else if (view === 'tab-strip') mount(TabStrip, { target });
  else mount(Main, { target, props: { route: rest.join('/') } });
});

window.addEventListener('contextmenu', (e) => {
  if (view === 'note' || !(e.target as HTMLElement).closest('input, textarea')) e.preventDefault();
});
