import { mount } from 'svelte';
import './lib/system/log';
import './theme.css';
import SettingsApp from './windows/control/SettingsApp.svelte';

const app = mount(SettingsApp, {
  target: document.getElementById('app')!
});

export default app;
