import './theme.css';
import DockApp from './windows/dock/DockApp.svelte';

const app = new DockApp({
  target: document.getElementById('app')!
});

export default app;
