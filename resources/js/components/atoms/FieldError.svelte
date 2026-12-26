<script lang="ts">
    interface Props {
        message?: string | null;
    }

    let { message }: Props = $props();
</script>

{#if message}
    <p class="mt-1.5 text-xs text-red-600 dark:text-red-400" role="alert">{message}</p>
{/if}
