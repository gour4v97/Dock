import { mount } from 'svelte';
import './theme.css';
import ClockApp from './windows/clock/ClockApp.svelte';

const app = mount(ClockApp, {
  target: document.getElementById('app')!
});

export default app;
