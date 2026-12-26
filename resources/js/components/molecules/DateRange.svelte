<script lang="ts">
    import Icon from '@/components/atoms/Icon.svelte';
    import { formatRange } from '@/lib/format';

    interface Props {
        start: string;
        end?: string | null;
        class?: string;
    }

    let { start, end = null, class: className = '' }: Props = $props();
</script>

<span class="inline-flex items-center gap-1.5 text-sm text-gray-500 dark:text-gray-400 {className}">
    <Icon name="calendar" class="h-4 w-4" />
    {formatRange(start, end)}
</span>
