<script lang="ts">
  import { onMount } from 'svelte';
  import { extensionProblem } from '../../../lib/launcher/extensions/extension';
  import { settings } from '../../../lib/stores/settings';
  import Button from '../../../lib/ui/Button.svelte';
  import ButtonRow from '../../../lib/ui/ButtonRow.svelte';
  import SettingRow from '../../../lib/ui/SettingRow.svelte';
  import Toggle from '../../../lib/ui/Toggle.svelte';
  import {
    extensionsError,
    installedExtensions,
    loadExtensions,
    openExtensionsFolder,
    setExtensionEnabled
  } from '../state/extensions';

  $: ({ extensions: enabled, webSearches } = $settings.launcher);

  onMount(loadExtensions);
</script>

<!-- Coming back from the folder shows what was added there. -->
<svelte:window on:focus={() => void loadExtensions()} />

<SettingRow
  title="Extensions"
  sub="Small scripts that add results to the launcher. They can't use the internet or your files"
  error={$extensionsError}
>
  <ButtonRow>
    <Button size="sm" grow on:click={() => void openExtensionsFolder()}>Open folder</Button>
  </ButtonRow>
</SettingRow>

{#each $installedExtensions as extension (extension.id)}
  {@const problem = extensionProblem(extension, $installedExtensions, enabled, webSearches)}
  <SettingRow
    title={extension.name}
    sub={[extension.keyword && `Type "${extension.keyword}" and a space`, extension.description]
      .filter(Boolean)
      .join(' · ')}
    error={problem ?? ''}
  >
    <Toggle
      checked={enabled.includes(extension.id)}
      onChange={(on) => setExtensionEnabled(extension.id, on)}
    />
  </SettingRow>
{/each}
