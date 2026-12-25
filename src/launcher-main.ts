import { mount } from 'svelte';
import './lib/system/log';
import './theme.css';
import LauncherApp from './windows/launcher/LauncherApp.svelte';

const app = mount(LauncherApp, {
  target: document.getElementById('app')!
});

export default app;
