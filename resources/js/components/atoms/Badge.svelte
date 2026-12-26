<script lang="ts">
    import type { Snippet } from 'svelte';
    import { Badge as FlowbiteBadge, type BadgeProps } from 'flowbite-svelte';

    type Tone = 'brand' | 'neutral' | 'success' | 'warning' | 'danger' | 'info' | 'purple';

    interface Props extends Omit<BadgeProps, 'color'> {
        tone?: Tone;
        children: Snippet;
    }

    let { children, tone = 'brand', class: className = '', ...rest }: Props = $props();

    const colors: Record<Tone, BadgeProps['color']> = {
        brand: 'primary',
        neutral: 'gray',
        success: 'green',
        warning: 'yellow',
        danger: 'red',
        info: 'blue',
        purple: 'purple',
    };
</script>

<FlowbiteBadge color={colors[tone]} class={className} {...rest}>
    {@render children()}
</FlowbiteBadge>
