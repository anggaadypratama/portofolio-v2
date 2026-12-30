<script lang="ts">
    import type { Snippet } from "svelte";

    import Heading from "@/components/atoms/Heading.svelte";

    interface Props {
        title: string;
        description?: string;
        action?: Snippet;
    }

    let { title, description = "", action }: Props = $props();
</script>

<div
    class="mb-6 flex flex-col gap-4 sm:flex-row sm:items-center sm:justify-between"
>
    <div>
        <Heading level={2}>{title}</Heading>
        {#if description}
            <p class="mt-1 text-sm text-gray-500 dark:text-gray-400">
                {description}
            </p>
        {/if}
    </div>
    {#if action}
        <div class="flex shrink-0 items-center gap-2">{@render action()}</div>
    {/if}
</div>
