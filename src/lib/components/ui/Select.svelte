<!-- Select Component -->
<script lang="ts">
  import type { SelectProps, SelectOption } from '$lib/types';
  import { fly } from 'svelte/transition';
  import Icon from './Icon.svelte';
  
  let {
    options = [],
    value = '',
    placeholder = 'Select...',
    disabled = false,
    required = false,
    error = false,
    searchable = false,
    clearable = false,
    onChange,
    class: className,
    id,
    'data-testid': testId,
  } = $props();

  let isOpen = $state(false);
  let searchQuery = $state('');
  
  const selectedOption = $derived(options.find(o => o.value === value));
  const filteredOptions = $derived(options.filter(opt => 
    !opt.divider && opt.label.toLowerCase().includes(searchQuery.toLowerCase())
  ));

  function handleSelect(option: SelectOption) {
    if (option.disabled) return;
    onChange?.(option.value);
    isOpen = false;
    searchQuery = '';
  }

  function handleClear() {
    onChange?.('');
    isOpen = false;
  }

  function handleKeydown(event: KeyboardEvent) {
    if (event.key === 'Escape') {
      isOpen = false;
    }
  }
</script>

<div class="relative {className ?? ''}" {id} data-testid={testId}>
  <button
    type="button"
    class="select select-bordered w-full justify-start {error ? 'select-error' : ''} {disabled ? 'select-disabled' : ''}"
    {disabled}
    {required}
    aria-haspopup="listbox"
    aria-expanded={isOpen}
    aria-label={placeholder}
    onclick={() => { if (!disabled) isOpen = !isOpen; }}
    onkeydown={handleKeydown}
  >
    <span class="flex-1 text-left">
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
      onclick={(e) => { e.stopPropagation(); handleClear(); }}
      aria-label="Clear selection"
    >
      <Icon name="x" class="w-4 h-4" />
    </button>
  {/if}

  {#if isOpen}
    <div
      class="absolute z-[100] w-full mt-1 max-h-64 overflow-auto bg-base-100 rounded-lg border border-base-300 shadow-xl animate-slide-in-top"
      role="listbox"
      aria-label={placeholder}
    >
      {#if searchable}
        <div class="p-2 border-b border-base-300 sticky top-0 bg-base-100">
          <Input
            type="search"
            placeholder="Search..."
            value={searchQuery}
            onChange={(v) => searchQuery = v}
            leftIcon="search"
            class="w-full"
          />
        </div>
      {/if}

      <div class="py-1">
        {#each options as option}
          {#if option.divider}
            <hr class="border-base-300 my-1" />
          {:else}
            <button
              type="button"
              class="flex w-full items-center gap-3 px-3 py-2 text-left {value === option.value ? 'bg-primary/10 text-primary' : 'hover:bg-base-200'} {option.disabled ? 'opacity-50 cursor-not-allowed' : ''}"
              role="option"
              aria-selected={value === option.value}
              aria-disabled={option.disabled}
              onclick={() => handleSelect(option)}
            >
              {#if option.icon}
                <Icon name={option.icon} class="w-4 h-4 flex-shrink-0" />
              {/if}
              <span class="flex-1 truncate">{option.label}</span>
              {#if value === option.value}
                <Icon name="check" class="w-4 h-4 text-primary flex-shrink-0" />
              {/if}
            </button>
          {/if}
        {/each}
        
        {#if filteredOptions.length === 0 && searchable}
          <div class="px-3 py-2 text-center text-sm text-base-content/50">
            No options found
          </div>
        {/if}
      </div>
    </div>
  {/if}
</div>