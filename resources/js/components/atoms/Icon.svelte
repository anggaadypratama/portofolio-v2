<script lang="ts">
    interface Props {
        name: string;
        class?: string;
    }

    let { name, class: className = 'h-4 w-4' }: Props = $props();

    const stroke = {
        fill: 'none',
        stroke: 'currentColor',
        'stroke-width': '1.75',
        'stroke-linecap': 'round',
        'stroke-linejoin': 'round',
    } as const;
</script>

<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" class={className} aria-hidden="true" {...stroke}>
    {#if name === 'menu'}
        <path d="M4 6h16M4 12h16M4 18h16" />
    {:else if name === 'close'}
        <path d="M6 6l12 12M6 18L18 6" />
    {:else if name === 'arrow-right'}
        <path d="M5 12h14M13 6l6 6-6 6" />
    {:else if name === 'arrow-left'}
        <path d="M19 12H5M11 18l-6-6 6-6" />
    {:else if name === 'arrow-up-right'}
        <path d="M7 17L17 7M7 7h10v10" />
    {:else if name === 'chevron-down'}
        <path d="M6 9l6 6 6-6" />
    {:else if name === 'map-pin'}
        <path d="M12 21s7-5.5 7-11a7 7 0 1 0-14 0c0 5.5 7 11 7 11z" />
        <circle cx="12" cy="10" r="2.5" />
    {:else if name === 'mail'}
        <rect x="3" y="5" width="18" height="14" rx="2" />
        <path d="M3 7l9 6 9-6" />
    {:else if name === 'calendar'}
        <rect x="3" y="5" width="18" height="16" rx="2" />
        <path d="M16 3v4M8 3v4M3 11h18" />
    {:else if name === 'briefcase'}
        <rect x="3" y="7" width="18" height="13" rx="2" />
        <path d="M8 7V5a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2M3 12h18" />
    {:else if name === 'code'}
        <path d="M8 9l-4 3 4 3M16 9l4 3-4 3M14 5l-4 14" />
    {:else if name === 'graduation'}
        <path d="M2 9l10-5 10 5-10 5-10-5z" />
        <path d="M6 11.5V16c0 1.5 2.7 3 6 3s6-1.5 6-3v-4.5" />
    {:else if name === 'badge-check'}
        <circle cx="12" cy="8" r="5" />
        <path d="M9 12l-1 8 4-2 4 2-1-8M10 8l1.5 1.5L14 7" />
    {:else if name === 'send'}
        <path d="M22 2L11 13M22 2l-7 20-4-9-9-4 20-7" />
    {:else if name === 'folder'}
        <path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7z" />
    {:else if name === 'layers'}
        <path d="M12 2l9 5-9 5-9-5 9-5zM3 12l9 5 9-5M3 17l9 5 9-5" />
    {:else if name === 'dashboard'}
        <rect x="3" y="3" width="7" height="7" rx="1.5" />
        <rect x="14" y="3" width="7" height="7" rx="1.5" />
        <rect x="3" y="14" width="7" height="7" rx="1.5" />
        <rect x="14" y="14" width="7" height="7" rx="1.5" />
    {:else if name === 'user'}
        <circle cx="12" cy="8" r="4" />
        <path d="M4 21c0-4 3.6-6 8-6s8 2 8 6" />
    {:else if name === 'plus'}
        <path d="M12 5v14M5 12h14" />
    {:else if name === 'edit'}
        <path d="M12 20h9M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4L16.5 3.5z" />
    {:else if name === 'trash'}
        <path d="M3 6h18M8 6V4h8v2M19 6l-1 14H6L5 6M10 11v6M14 11v6" />
    {:else if name === 'eye'}
        <path d="M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12z" />
        <circle cx="12" cy="12" r="3" />
    {:else if name === 'check'}
        <path d="M5 12l5 5L20 7" />
    {:else if name === 'clock'}
        <circle cx="12" cy="12" r="9" />
        <path d="M12 7v5l3 2" />
    {:else if name === 'star'}
        <path d="M12 3l2.8 5.7 6.2.9-4.5 4.4 1.1 6.2L12 17.3 6.4 20.2l1.1-6.2L3 9.6l6.2-.9L12 3z" />
    {:else if name === 'external'}
        <path d="M14 3h7v7M21 3l-9 9M10 5H5a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-5" />
    {:else if name === 'lock'}
        <rect x="5" y="11" width="14" height="10" rx="2" />
        <path d="M8 11V7a4 4 0 0 1 8 0v4" />
    {:else if name === 'inbox'}
        <path d="M3 13l3-7h12l3 7v6a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1v-6z" />
        <path d="M3 13h5l1 2h6l1-2h5" />
    {:else if name === 'logout'}
        <path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4M16 17l5-5-5-5M21 12H9" />
    {:else if name === 'sparkles'}
        <path d="M12 3l1.7 4.3L18 9l-4.3 1.7L12 15l-1.7-4.3L6 9l4.3-1.7L12 3zM19 14l.9 2.1L22 17l-2.1.9L19 20l-.9-2.1L16 17l2.1-.9L19 14z" />
    {:else if name === 'globe'}
        <circle cx="12" cy="12" r="9" />
        <path d="M3 12h18M12 3c2.5 2.4 4 5.6 4 9s-1.5 6.6-4 9c-2.5-2.4-4-5.6-4-9s1.5-6.6 4-9z" />
    {:else if name === 'bell'}
        <path d="M18 8a6 6 0 1 0-12 0c0 6-2 7-2 7h16s-2-1-2-7M10.5 21a2 2 0 0 0 3 0" />
    {:else}
        <circle cx="12" cy="12" r="9" />
    {/if}
</svg>
