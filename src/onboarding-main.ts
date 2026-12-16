import { mount } from 'svelte';
import './theme.css';
import OnboardingApp from './windows/onboarding/OnboardingApp.svelte';

const app = mount(OnboardingApp, {
  target: document.getElementById('app')!
});

export default app;
