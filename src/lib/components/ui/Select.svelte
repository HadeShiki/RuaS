<!-- Select Component -->
<script lang="ts">
  import type { SelectProps, SelectOption } from '$lib/types';
  import Icon from './Icon.svelte';
  import Input from './Input.svelte';

  let {
    options = [],
    value = '',
    placeholder = 'Select...',
    disabled = false,
    error = false,
    searchable = false,
    clearable = false,
    onChange,
    class: className,
    id,
    labelledby,
    describedby,
    'data-testid': testId,
  }: SelectProps = $props();

  let isOpen = $state(false);
  let searchQuery = $state('');
  let container: HTMLDivElement | undefined = $state();

  const selectedOption = $derived(options.find(option => option.value === value));
  const filteredOptions = $derived(
    options.filter(
      option => !option.divider && option.label.toLowerCase().includes(searchQuery.toLowerCase())
    )
  );

  function selectOption(option: SelectOption) {
    if (option.disabled) return;
    onChange?.(option.value);
    isOpen = false;
    searchQuery = '';
  }

  function clearSelection() {
    onChange?.('');
    isOpen = false;
  }

  function handleWindowClick(event: MouseEvent) {
    if (isOpen && container && !container.contains(event.target as Node)) {
      isOpen = false;
    }
  }
</script>

<svelte:window onclick={handleWindowClick} />

<div class="relative {className ?? ''}" {id} data-testid={testId} bind:this={container}>
  <button
    type="button"
    class="select select-bordered w-full justify-start text-left {error ? 'select-error' : ''}"
    {disabled}
    aria-haspopup="listbox"
    aria-expanded={isOpen}
    aria-labelledby={labelledby}
    aria-describedby={describedby}
    aria-label={labelledby ? undefined : (selectedOption?.label ?? placeholder)}
    onclick={() => (isOpen = !isOpen)}
    onkeydown={event => {
      if (event.key === 'Escape') isOpen = false;
    }}
  >
    <span class="flex-1 truncate">
      {#if value && selectedOption}
        {selectedOption.label}
      {:else}
        <span class="text-base-content/50">{placeholder}</span>
      {/if}
    </span>
    <Icon name={isOpen ? 'chevron-up' : 'chevron-down'} class="w-4 h-4 text-base-content/50" />
  </button>

  {#if clearable && value && !disabled}
    <button
      type="button"
      class="absolute right-8 top-1/2 -translate-y-1/2 btn btn-ghost btn-xs btn-circle"
      onclick={event => {
        event.stopPropagation();
        clearSelection();
      }}
      aria-label="Clear selection"
    >
      <Icon name="x" class="w-4 h-4" />
    </button>
  {/if}

  {#if isOpen}
    <div
      class="menu-pop absolute z-[100] left-0 w-full mt-1 max-h-64 overflow-auto bg-base-100 rounded-lg border border-base-300 shadow-xl"
      role="listbox"
      aria-label={placeholder}
    >
      {#if searchable}
        <div class="p-2 border-b border-base-300 sticky top-0 bg-base-100">
          <Input
            type="search"
            placeholder="Search..."
            value={searchQuery}
            onChange={next => (searchQuery = next)}
            leftIcon="search"
          />
        </div>
      {/if}

      <div class="py-1">
        {#each filteredOptions as option (option.value)}
          <button
            type="button"
            class="flex w-full items-center gap-3 px-3 py-2 text-left transition-colors duration-150 {value === option.value ? 'bg-primary/10 text-primary' : 'hover:bg-base-200'} {option.disabled ? 'opacity-50 cursor-not-allowed' : ''}"
            role="option"
            aria-selected={value === option.value}
            aria-disabled={option.disabled}
            onclick={() => selectOption(option)}
          >
            {#if option.icon}
              <Icon name={option.icon} class="w-4 h-4 flex-shrink-0" />
            {/if}
            <span class="flex-1 truncate">{option.label}</span>
            {#if value === option.value}
              <Icon name="check" class="w-4 h-4 text-primary flex-shrink-0" />
            {/if}
          </button>
        {/each}

        {#if filteredOptions.length === 0}
          <div class="px-3 py-2 text-center text-sm text-base-content/50">No options found</div>
        {/if}
      </div>
    </div>
  {/if}
</div>
