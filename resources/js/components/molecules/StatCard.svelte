<script lang="ts">
    import { Card } from 'flowbite-svelte';

    import Icon from '@/components/atoms/Icon.svelte';

    interface Props {
        label: string;
        value: number | string;
        description?: string;
        icon?: string;
    }

    let { label, value, description = '', icon = 'layers' }: Props = $props();
</script>

<Card class="border border-gray-200/80 bg-white shadow-xs transition hover:shadow-md dark:border-gray-800 dark:bg-gray-900">
    <div class="flex items-start justify-between gap-4">
        <div class="min-w-0">
            <p class="text-sm font-medium text-gray-500 dark:text-gray-400">{label}</p>
            <p class="mt-1.5 text-3xl font-semibold tracking-tight text-gray-900 dark:text-white">{value}</p>
            {#if description}
                <p class="mt-1 truncate text-xs text-gray-500 dark:text-gray-400">{description}</p>
            {/if}
        </div>
        <span class="flex h-11 w-11 shrink-0 items-center justify-center rounded-xl bg-primary-50 text-primary-600 dark:bg-primary-950 dark:text-primary-300">
            <Icon name={icon} class="h-5 w-5" />
        </span>
    </div>
</Card>
