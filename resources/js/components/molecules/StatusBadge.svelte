<script lang="ts">
    import { statusLabel } from '@/lib/format';
    import type { InquiryStatus } from '@/types';

    interface Props {
        status: InquiryStatus;
        class?: string;
    }

    let { status, class: className = '' }: Props = $props();
</script>

<span class="stamp stamp--{status} {className}">{statusLabel(status)}</span>
