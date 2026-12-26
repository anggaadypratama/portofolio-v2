<script lang="ts">
    import { usePage } from '@inertiajs/svelte';

    import Icon from '@/components/atoms/Icon.svelte';

    const page = usePage();
    const message = $derived(typeof page.flash?.toast === 'string' ? page.flash.toast : '');
    const error = $derived(typeof page.flash?.error === 'string' ? page.flash.error : '');

    let visible = $state(true);

    $effect(() => {
        if (message || error) {
            visible = true;
            const timer = setTimeout(() => (visible = false), 5000);
            return () => clearTimeout(timer);
        }
    });
</script>

{#if (message || error) && visible}
    <div class="fixed right-4 bottom-4 z-[80] max-w-sm" role="status" aria-live="polite">
        <div
            class="flex items-start gap-3 rounded-xl border px-4 py-3 shadow-lg backdrop-blur {error
                ? 'border-red-200 bg-red-50 text-red-900 dark:border-red-900 dark:bg-red-950 dark:text-red-100'
                : 'border-emerald-200 bg-white text-gray-900 dark:border-emerald-900 dark:bg-gray-900 dark:text-gray-100'}"
        >
            <span class="mt-0.5 flex h-6 w-6 shrink-0 items-center justify-center rounded-full {error ? 'bg-red-600 text-white' : 'bg-emerald-600 text-white'}">
                <Icon name={error ? 'close' : 'check'} class="h-3.5 w-3.5" />
            </span>
            <p class="text-sm font-medium">{error || message}</p>
            <button type="button" class="ml-2 opacity-60 hover:opacity-100" aria-label="Tutup notifikasi" onclick={() => (visible = false)}>
                <Icon name="close" class="h-4 w-4" />
            </button>
        </div>
    </div>
{/if}
