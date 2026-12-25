import { mount } from 'svelte';
import './lib/system/log';
import './theme.css';
import DockApp from './windows/dock/DockApp.svelte';

const app = mount(DockApp, {
  target: document.getElementById('app')!
});

export default app;
