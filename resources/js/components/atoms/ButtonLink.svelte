<script lang="ts">
    import { Link } from '@inertiajs/svelte';
    import type { Snippet } from 'svelte';

    import { buttonClass, type ButtonSize, type ButtonVariant } from '@/lib/button';

    interface Props {
        href: string;
        children: Snippet;
        variant?: ButtonVariant;
        size?: ButtonSize;
        class?: string;
        method?: 'get' | 'post' | 'put' | 'patch' | 'delete';
        [key: string]: unknown;
    }

    let { href, children, variant = 'secondary', size = 'sm', class: className = '', method = 'get', ...rest }: Props = $props();
</script>

<Link {href} {method} class={buttonClass(variant, size, className)} {...rest}>
    {@render children()}
</Link>
