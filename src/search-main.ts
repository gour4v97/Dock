import { mount } from 'svelte';
import './theme.css';
import SearchApp from './windows/search/SearchApp.svelte';

const app = mount(SearchApp, {
  target: document.getElementById('app')!
});

export default app;
