<script lang="ts">
    import Badge from '@/components/atoms/Badge.svelte';
    import { statusLabel } from '@/lib/format';
    import type { InquiryStatus } from '@/types';

    interface Props {
        status: InquiryStatus;
    }

    let { status }: Props = $props();

    const tones = {
        unread: 'warning',
        read: 'info',
        replied: 'success',
        archived: 'neutral',
    } as const;
</script>

<Badge tone={tones[status]}>{statusLabel(status)}</Badge>
