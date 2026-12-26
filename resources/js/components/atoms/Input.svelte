<script lang="ts">
    import type { HTMLInputAttributes } from 'svelte/elements';

    import { errorFieldClass, fieldClass } from '@/lib/styles';

    interface Props extends HTMLInputAttributes {
        invalid?: boolean;
    }

    let { class: className = '', invalid = false, ...rest }: Props = $props();
</script>

<input {...rest} aria-invalid={invalid || rest['aria-invalid']} class="{fieldClass} {invalid ? errorFieldClass : ''} {className}" />
