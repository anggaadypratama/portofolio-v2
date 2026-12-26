<script lang="ts">
    import type { Snippet } from 'svelte';

    interface Props {
        class?: string;
        padded?: boolean;
        children: Snippet;
    }

    let { class: className = '', padded = true, children }: Props = $props();
</script>

<div
    class="rounded-2xl border border-gray-200/80 bg-white shadow-xs dark:border-gray-800 dark:bg-gray-900 {padded ? 'p-6' : ''} {className}"
>
    {@render children()}
</div>
