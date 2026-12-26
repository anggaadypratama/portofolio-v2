<script lang="ts">
    import type { Snippet } from 'svelte';

    interface Props {
        level?: 1 | 2 | 3 | 4;
        class?: string;
        children: Snippet;
    }

    let { level = 2, class: className = '', children }: Props = $props();

    const sizes = {
        1: 'text-4xl font-semibold tracking-tight sm:text-5xl',
        2: 'text-2xl font-semibold tracking-tight sm:text-3xl',
        3: 'text-lg font-semibold tracking-tight sm:text-xl',
        4: 'text-base font-semibold',
    } as const;
</script>

{#if level === 1}
    <h1 class="{sizes[1]} {className}">{@render children()}</h1>
{:else if level === 2}
    <h2 class="{sizes[2]} {className}">{@render children()}</h2>
{:else if level === 3}
    <h3 class="{sizes[3]} {className}">{@render children()}</h3>
{:else}
    <h4 class="{sizes[4]} {className}">{@render children()}</h4>
{/if}
