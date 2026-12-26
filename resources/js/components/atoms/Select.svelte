<script lang="ts">
    import type { Snippet } from 'svelte';
    import type { HTMLSelectAttributes } from 'svelte/elements';

    import { errorFieldClass, fieldClass } from '@/lib/styles';

    interface Props extends HTMLSelectAttributes {
        invalid?: boolean;
        children: Snippet;
    }

    let { class: className = '', invalid = false, children, ...rest }: Props = $props();
</script>

<select {...rest} aria-invalid={invalid || rest['aria-invalid']} class="{fieldClass} {invalid ? errorFieldClass : ''} {className}">
    {@render children()}
</select>
