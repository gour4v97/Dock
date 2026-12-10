import './theme.css';
import ClockApp from './windows/clock/ClockApp.svelte';

const app = new ClockApp({
  target: document.getElementById('app')!
});

export default app;
