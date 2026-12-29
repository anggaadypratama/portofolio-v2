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
    <div class="relative w-full overflow-hidden bg-raised {className}">
        {#if src && !failed}
            <img src={src} alt={title} loading="lazy" class="h-full w-full object-cover" onerror={() => (failed = true)} />
        {:else}
            <div class="absolute inset-0 flex flex-col items-center justify-center gap-3 px-6 text-center">
                <span class="flex h-11 w-11 items-center justify-center rounded-xl border border-rule bg-card">
                    <Icon name="layers" class="h-5 w-5 text-mute" />
                </span>
                <p class="max-w-xs text-sm leading-5 font-medium text-sub">{title}</p>
            </div>
        {/if}
    </div>
{/key}
