import { mount } from 'svelte';
import './lib/system/log';
import './theme.css';
import CalendarApp from './windows/calendar/CalendarApp.svelte';

const app = mount(CalendarApp, {
  target: document.getElementById('app')!
});

export default app;
