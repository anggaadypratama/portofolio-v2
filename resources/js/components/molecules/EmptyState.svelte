<script lang="ts">
    import type { Snippet } from 'svelte';

    import Icon from '@/components/atoms/Icon.svelte';

    interface Props {
        title: string;
        description?: string;
        icon?: string;
        action?: Snippet;
    }

    let { title, description = '', icon = 'sparkles', action }: Props = $props();
</script>

<div class="flex flex-col items-center justify-center rounded-2xl border border-dashed border-gray-300 bg-gray-50/70 px-6 py-12 text-center dark:border-gray-700 dark:bg-gray-900/40">
    <span class="flex h-12 w-12 items-center justify-center rounded-full bg-white text-gray-500 shadow-xs dark:bg-gray-800 dark:text-gray-400">
        <Icon name={icon} class="h-5 w-5" />
    </span>
    <h3 class="mt-3 text-sm font-semibold text-gray-900 dark:text-white">{title}</h3>
    {#if description}
        <p class="mt-1 max-w-sm text-sm text-gray-500 dark:text-gray-400">{description}</p>
    {/if}
    {#if action}
        <div class="mt-4">{@render action()}</div>
    {/if}
</div>
