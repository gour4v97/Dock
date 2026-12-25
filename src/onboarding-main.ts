import { mount } from 'svelte';
import './lib/system/log';
import './theme.css';
import OnboardingApp from './windows/onboarding/OnboardingApp.svelte';

const app = mount(OnboardingApp, {
  target: document.getElementById('app')!
});

export default app;
