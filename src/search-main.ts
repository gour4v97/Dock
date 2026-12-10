import './theme.css';
import SearchApp from './windows/search/SearchApp.svelte';

const app = new SearchApp({
  target: document.getElementById('app')!
});

export default app;
