<script lang="ts">
    import type { Snippet } from 'svelte';

    import Toast from '@/components/molecules/Toast.svelte';

    interface Props {
        children: Snippet;
        title?: string;
        subtitle?: string;
    }

    let { children, title = '', subtitle = '' }: Props = $props();
</script>

<div class="relative flex min-h-screen items-center justify-center overflow-hidden bg-gray-50 px-5 py-12 dark:bg-gray-950">
    <div class="pointer-events-none absolute inset-0 bg-[radial-gradient(ellipse_at_top,rgba(64,92,245,0.12),transparent_55%)]"></div>
    <div class="relative w-full max-w-md">
        {#if title}
            <div class="mb-6 text-center">
                <h1 class="text-2xl font-semibold tracking-tight text-gray-900 dark:text-white">{title}</h1>
                {#if subtitle}
                    <p class="mt-1.5 text-sm text-gray-500 dark:text-gray-400">{subtitle}</p>
                {/if}
            </div>
        {/if}
        {@render children()}
    </div>
    <Toast />
</div>
