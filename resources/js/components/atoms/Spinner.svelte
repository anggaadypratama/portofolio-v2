<script lang="ts">
    interface Props {
        class?: string;
    }

    let { class: className = 'h-4 w-4' }: Props = $props();
</script>

<svg class="animate-spin {className}" xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" aria-hidden="true">
    <circle class="opacity-25" cx="12" cy="12" r="9" stroke="currentColor" stroke-width="4"></circle>
    <path class="opacity-75" fill="currentColor" d="M12 3a9 9 0 1 0 9 9h-3a6 6 0 1 1-6-6V3z"></path>
</svg>
