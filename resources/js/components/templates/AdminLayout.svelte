<script lang="ts">
    import type { Snippet } from "svelte";

    import Icon from "@/components/atoms/Icon.svelte";
    import Toast from "@/components/molecules/Toast.svelte";
    import AdminSidebar from "@/components/organisms/AdminSidebar.svelte";

    interface Props {
        title: string;
        subtitle?: string;
        children: Snippet;
    }

    let { title, subtitle = "", children }: Props = $props();

    let sidebarOpen = $state(false);

    const today = new Intl.DateTimeFormat("id-ID", {
        weekday: "long",
        day: "numeric",
        month: "long",
        year: "numeric",
    }).format(new Date());
</script>

<div class="min-h-screen bg-navy text-ink antialiased">
    <AdminSidebar isOpen={sidebarOpen} close={() => (sidebarOpen = false)} />

    <div class="lg:pl-[272px] p-2 bg-navy">
        <div class="bg-paper rounded-2xl h-[calc(100svh-1rem)] overflow-auto">
            <header
                class="sticky top-0 z-30 flex h-14 items-center justify-between gap-4 border-b border-rule px-5 lg:px-8 shadow-[0_12px_40px_rgba(0,0,0,0.25)] backdrop-blur-xl"
            >
                <div class="flex min-w-0 items-center gap-3">
                    <button
                        type="button"
                        class="inline-flex h-9 w-9 shrink-0 items-center justify-center rounded-[10px] border-b border-line bg-card text-ink transition-colors duration-150 hover:bg-raised lg:hidden"
                        aria-label="Buka navigasi"
                        onclick={() => (sidebarOpen = true)}
                    >
                        <Icon name="menu" class="h-4 w-4" />
                    </button>
                    <p
                        class="flex min-w-0 items-center gap-2 text-[13px] leading-5"
                    >
                        <span class="truncate font-bold text-ink">{title}</span>
                        {#if subtitle}
                            <span
                                class="hidden shrink-0 font-semibold text-mute sm:inline"
                                aria-hidden="true"
                            >
                                /
                            </span>
                            <span
                                class="hidden truncate font-semibold text-mute sm:inline"
                            >
                                {subtitle}
                            </span>
                        {/if}
                    </p>
                </div>

                <p
                    class="hidden shrink-0 text-[13px] leading-5 font-semibold text-mute sm:block"
                >
                    {today}
                </p>
            </header>

            <main class="mx-auto w-full max-w-[1320px] px-5 pt-6 pb-20 lg:px-8">
                {@render children()}
            </main>
        </div>
    </div>

    <Toast />
</div>
