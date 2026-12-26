<script lang="ts">
    import { initials } from '@/lib/format';

    interface Props {
        src?: string | null;
        name: string;
        class?: string;
        imgClass?: string;
        shapeClass?: string;
    }

    let {
        src,
        name,
        class: className = 'h-12 w-12 text-base',
        imgClass = 'object-cover',
        shapeClass = 'rounded-full',
    }: Props = $props();

    let failed = $state(false);
</script>

{#key src}
    <span
        class="relative inline-flex shrink-0 items-center justify-center overflow-hidden {shapeClass} bg-gradient-to-br from-primary-500 to-primary-800 font-semibold text-white ring-2 ring-white/70 dark:ring-gray-800 {className}"
        aria-label={name}
    >
        {#if src && !failed}
            <img src={src} alt={name} class="h-full w-full {imgClass}" onerror={() => (failed = true)} />
        {:else}
            {initials(name)}
        {/if}
    </span>
{/key}
