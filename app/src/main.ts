import { mount } from 'svelte';
import './lib/base.css';
import { startInfo } from './lib/info.svelte';
import Main from './views/Main.svelte';
import Note from './views/Note.svelte';

const [view, ...rest] = location.hash.replace(/^#/, '').split('/');
const target = document.getElementById('app')!;
document.body.dataset.view = view;

// A nyelv és a téma ismeretében rajzolunk először, hogy ne villanjon fel más nyelven.
startInfo().then(async () => {
  if (view === 'note') mount(Note, { target, props: { id: rest[0] } });
  else if (view === 'phone') mount((await import('./phone/Phone.svelte')).default, { target });
  else mount(Main, { target, props: { route: rest.join('/') } });
});

window.addEventListener('contextmenu', (e) => {
  if (view === 'note' || !(e.target as HTMLElement).closest('input, textarea')) e.preventDefault();
});
