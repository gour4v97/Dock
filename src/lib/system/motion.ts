import { readable } from 'svelte/store';

const query = window.matchMedia('(prefers-reduced-motion: reduce)');

/** True while "Animation effects" is turned off in Windows. */
export const reducedMotion = readable(query.matches, (set) => {
  const update = () => set(query.matches);
  update();
  query.addEventListener('change', update);
  return () => query.removeEventListener('change', update);
});
