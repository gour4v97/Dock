import { mount } from 'svelte';
import './theme.css';
import LauncherApp from './windows/launcher/LauncherApp.svelte';

const app = mount(LauncherApp, {
  target: document.getElementById('app')!
});

export default app;
