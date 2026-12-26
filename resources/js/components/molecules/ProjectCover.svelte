<script lang="ts">
    import Icon from '@/components/atoms/Icon.svelte';

    interface Props {
        src?: string | null;
        title: string;
        class?: string;
    }

    let { src, title, class: className = 'aspect-[16/10]' }: Props = $props();

    let failed = $state(false);
</script>

{#key src}
    <div class="relative w-full overflow-hidden bg-gradient-to-br from-primary-600 via-primary-800 to-gray-900 {className}">
        {#if src && !failed}
            <img src={src} alt={title} loading="lazy" class="h-full w-full object-cover" onerror={() => (failed = true)} />
        {:else}
            <div class="absolute inset-0 flex flex-col items-center justify-center px-6 text-center text-white/90">
                <span class="flex h-12 w-12 items-center justify-center rounded-2xl bg-white/15 backdrop-blur">
                    <Icon name="layers" class="h-6 w-6" />
                </span>
                <p class="mt-3 max-w-xs text-sm font-semibold tracking-tight">{title}</p>
            </div>
            <div class="absolute inset-0 opacity-20 [background-image:radial-gradient(circle_at_1px_1px,white_1px,transparent_0)] [background-size:18px_18px]"></div>
        {/if}
    </div>
{/key}
