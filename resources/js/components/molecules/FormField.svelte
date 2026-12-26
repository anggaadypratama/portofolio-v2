<script lang="ts">
    import type { Snippet } from 'svelte';

    import FieldError from '@/components/atoms/FieldError.svelte';
    import Label from '@/components/atoms/Label.svelte';

    interface Props {
        label: string;
        name: string;
        error?: string | null;
        hint?: string;
        required?: boolean;
        class?: string;
        children: Snippet;
    }

    let { label, name, error = '', hint = '', required = false, class: className = '', children }: Props = $props();
</script>

<div class={className}>
    <Label for={name}>
        {label}
        {#if required}<span class="text-red-500" aria-hidden="true">*</span>{/if}
    </Label>
    <div class="mt-1.5">
        {@render children()}
    </div>
    {#if hint}
        <p class="mt-1.5 text-xs text-gray-500 dark:text-gray-400">{hint}</p>
    {/if}
    <FieldError message={error} />
</div>
