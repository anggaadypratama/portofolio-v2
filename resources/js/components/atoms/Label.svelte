<script lang="ts">
    import type { Snippet } from 'svelte';
    import type { HTMLLabelAttributes } from 'svelte/elements';

    import { labelClass } from '@/lib/styles';

    interface Props extends HTMLLabelAttributes {
        children: Snippet;
    }

    let { children, class: className = '', ...rest }: Props = $props();
</script>

<label {...rest} class="{labelClass} {className}">{@render children()}</label>
