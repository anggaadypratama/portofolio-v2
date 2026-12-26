<script lang="ts">
    import type { Snippet } from 'svelte';

    interface Props {
        tone?: 'info' | 'success' | 'warning' | 'danger';
        class?: string;
        children: Snippet;
    }

    let { tone = 'info', class: className = '', children }: Props = $props();

    const palettes = {
        info: 'border-primary-200 bg-primary-50 text-primary-800 dark:border-primary-900 dark:bg-primary-950/60 dark:text-primary-200',
        success: 'border-emerald-200 bg-emerald-50 text-emerald-800 dark:border-emerald-900 dark:bg-emerald-950/60 dark:text-emerald-200',
        warning: 'border-amber-200 bg-amber-50 text-amber-800 dark:border-amber-900 dark:bg-amber-950/60 dark:text-amber-200',
        danger: 'border-red-200 bg-red-50 text-red-800 dark:border-red-900 dark:bg-red-950/60 dark:text-red-200',
    } as const;
</script>

<div role="status" class="rounded-xl border px-4 py-3 text-sm {palettes[tone]} {className}">
    {@render children()}
</div>
