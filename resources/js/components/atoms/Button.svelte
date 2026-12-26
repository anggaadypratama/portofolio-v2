<script lang="ts">
    import type { Snippet } from 'svelte';

    import { buttonClass, type ButtonSize, type ButtonVariant } from '@/lib/button';

    interface Props {
        children: Snippet;
        variant?: ButtonVariant;
        size?: ButtonSize;
        type?: 'button' | 'submit' | 'reset';
        disabled?: boolean;
        class?: string;
        title?: string;
        onclick?: (event: MouseEvent) => void;
        [key: string]: unknown;
    }

    let {
        children,
        variant = 'primary',
        size = 'sm',
        type = 'button',
        disabled = false,
        class: className = '',
        title,
        onclick,
        ...rest
    }: Props = $props();
</script>

<button
    {...rest}
    {type}
    {disabled}
    {title}
    {onclick}
    class={buttonClass(variant, size, className)}
>
    {@render children()}
</button>
