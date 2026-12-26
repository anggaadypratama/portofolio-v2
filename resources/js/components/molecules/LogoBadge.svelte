<script lang="ts">
    import { initials } from '@/lib/format';

    interface Props {
        src?: string | null;
        name: string;
        class?: string;
    }

    let { src, name, class: className = 'h-8 w-8 text-xs' }: Props = $props();

    let failed = $state(false);
</script>

{#key src}
    <span
        class="inline-flex shrink-0 items-center justify-center overflow-hidden rounded-lg border border-gray-200 bg-white p-1.5 font-semibold text-gray-600 dark:border-gray-700 dark:bg-gray-800 dark:text-gray-300 {className}"
    >
        {#if src && !failed}
            <img src={src} alt={name} class="h-full w-full object-contain" onerror={() => (failed = true)} />
        {:else}
            {initials(name)}
        {/if}
    </span>
{/key}
