<script lang="ts">
    import type { Snippet } from "svelte";

    interface Props {
        isActive: boolean;
        closed: (val: boolean) => void;
        children: Snippet;
    }

    let { isActive, closed, children }: Props = $props();
</script>

<svelte:window
    onkeydown={(event) => {
        if (isActive && event.key === "Escape") closed(false);
    }}
/>

{#if isActive}
    <div class="fixed inset-0 z-50 overflow-y-auto">
        <button
            type="button"
            class="fixed inset-0 bg-navy/50 backdrop-blur-sm"
            aria-label="Tutup modal"
            onclick={() => closed(false)}
        ></button>
        <div
            class="pointer-events-none relative flex min-h-full items-start justify-center p-4 sm:p-6"
        >
            <div
                class="pointer-events-auto w-full max-w-5xl"
                role="dialog"
                aria-modal="true"
                tabindex="-1"
            >
                {@render children()}
            </div>
        </div>
    </div>
{/if}
