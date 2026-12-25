import { mount } from 'svelte';
import './lib/system/log';
import './theme.css';
import ClockApp from './windows/clock/ClockApp.svelte';

const app = mount(ClockApp, {
  target: document.getElementById('app')!
});

export default app;
