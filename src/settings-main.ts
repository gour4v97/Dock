import './theme.css';
import SettingsApp from './windows/settings/SettingsApp.svelte';

const app = new SettingsApp({
  target: document.getElementById('app')!
});

export default app;
