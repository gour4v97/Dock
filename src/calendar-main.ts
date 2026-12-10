import './theme.css';
import CalendarApp from './windows/calendar/CalendarApp.svelte';

const app = new CalendarApp({
  target: document.getElementById('app')!
});

export default app;
