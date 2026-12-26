<script lang="ts">
    import type { HTMLTextareaAttributes } from 'svelte/elements';

    import { errorFieldClass, fieldClass } from '@/lib/styles';

    interface Props extends HTMLTextareaAttributes {
        invalid?: boolean;
    }

    let { class: className = '', invalid = false, ...rest }: Props = $props();
</script>

<textarea {...rest} aria-invalid={invalid || rest['aria-invalid']} class="{fieldClass} min-h-28 {invalid ? errorFieldClass : ''} {className}"></textarea>
