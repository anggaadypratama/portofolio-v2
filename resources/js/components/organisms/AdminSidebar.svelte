<script lang="ts">
    import { Link, router, usePage } from "@inertiajs/svelte";

    import Icon from "@/components/atoms/Icon.svelte";
    import { initials } from "@/lib/format";
    import type { SharedProps } from "@/types";

    interface Props {
        isOpen: boolean;
        close: () => void;
    }

    let { isOpen, close }: Props = $props();

    const page = usePage();
    const shared = $derived(
        page.props as unknown as SharedProps & {
            stats?: { inquiries?: { unread?: number } };
        },
    );
    const user = $derived(shared.auth?.user ?? null);
    const appName = $derived(shared.name ?? "Portofolio");
    const unread = $derived(Number(shared.stats?.inquiries?.unread ?? 0));
    const path = $derived(page.url.split("?")[0]);

    const groups = [
        {
            label: "Utama",
            items: [
                { href: "/dashboard", label: "Dashboard", icon: "dashboard" },
                { href: "/profile", label: "Profil", icon: "user" },
            ],
        },
        {
            label: "Konten",
            items: [
                {
                    href: "/experiences",
                    label: "Pengalaman",
                    icon: "briefcase",
                },
                { href: "/projects", label: "Proyek", icon: "folder" },
                {
                    href: "/skills/categories",
                    label: "Kategori keterampilan",
                    icon: "layers",
                },
                { href: "/skills/tools", label: "Tools", icon: "code" },
                {
                    href: "/educations",
                    label: "Pendidikan",
                    icon: "graduation",
                },
                {
                    href: "/certifications",
                    label: "Sertifikasi",
                    icon: "badge-check",
                },
                { href: "/contacts", label: "Kontak", icon: "globe" },
            ],
        },
        {
            label: "Komunikasi",
            items: [
                { href: "/inquiries", label: "Kotak masuk", icon: "inbox" },
            ],
        },
    ];

    function isActive(href: string): boolean {
        if (href === "/dashboard")
            return path === "/dashboard" || path === "/admin";
        return path === href || path.startsWith(`${href}/`);
    }

    function logout() {
        router.post("/logout");
    }
</script>

{#if isOpen}
    <button
        type="button"
        class="fixed inset-0 z-40 bg-gray-950/60 lg:hidden"
        aria-label="Tutup navigasi"
        onclick={close}
    ></button>
{/if}

<aside
    class="fixed inset-y-0 left-0 z-50 flex w-[272px] flex-col bg-navy text-ice transition-transform duration-200 ease-[cubic-bezier(0.22,1,0.36,1)] lg:translate-x-0 {isOpen
        ? 'translate-x-0'
        : '-translate-x-full'}"
    aria-label="Navigasi administrasi"
>
    <div class="flex h-full flex-col px-4 pt-5 pb-4">
        <Link
            href="/dashboard"
            onclick={close}
            class="flex items-center gap-2.5 rounded-[10px] px-1 py-1"
        >
            <span
                class="flex h-10 w-10 items-center justify-center rounded-[10px] bg-skyblue font-display text-[20px] font-semibold text-navy"
            >
                {appName.slice(0, 1).toUpperCase()}
            </span>
            <span class="min-w-0">
                <span
                    class="block truncate font-display text-[19px] leading-6 font-semibold text-ice"
                >
                    {appName}
                </span>
                <span class="eyebrow block text-skyblue">Administrasi</span>
            </span>
        </Link>

        <nav
            class="mt-7 flex-1 overflow-y-auto"
            aria-label="Navigasi administrasi"
        >
            {#each groups as group, index}
                <div class={index === 0 ? "" : "mt-6"}>
                    <p class="eyebrow mb-2 px-3 text-[#89a6c4]">
                        {group.label}
                    </p>
                    <ul class="space-y-0.5">
                        {#each group.items as item}
                            {@const active = isActive(item.href)}
                            {@const inbox = item.href === "/inquiries"}
                            <li>
                                <Link
                                    href={item.href}
                                    onclick={close}
                                    aria-current={active ? "page" : undefined}
                                    class="group relative flex h-9 items-center gap-2.5 rounded-[10px] px-3 text-[14px] leading-5 transition-colors duration-150 {active
                                        ? 'bg-flag font-bold text-navy'
                                        : 'font-semibold text-icebody hover:bg-navycard hover:text-ice'}"
                                >
                                    <Icon
                                        name={item.icon}
                                        class="h-4 w-4 shrink-0 {active
                                            ? 'text-navy'
                                            : 'text-[#89a6c4] group-hover:text-ice'}"
                                    />
                                    <span class="truncate">{item.label}</span>
                                    {#if inbox && unread > 0}
                                        <span
                                            class="ml-auto inline-flex h-5 min-w-5 items-center justify-center rounded-full bg-flag px-1.5 text-[11px] leading-none font-extrabold text-navy tabular-nums"
                                        >
                                            {unread}
                                        </span>
                                    {/if}
                                </Link>
                            </li>
                        {/each}
                    </ul>
                </div>
            {/each}
        </nav>

        <div class="mt-4 px-1 py-3 rounded-lg bg-navyline">
            <div class="flex items-center gap-2.5 px-2">
                <span
                    class="flex h-8 w-8 shrink-0 items-center justify-center rounded-full bg-navycard text-xs font-extrabold text-skyblue"
                >
                    {initials(user?.name)}
                </span>
                <p
                    class="min-w-0 flex-1 truncate text-[13px] leading-5 font-bold text-ice"
                    title={user?.name ?? ""}
                >
                    {user?.name ?? "Administrator"}
                </p>
                <button
                    type="button"
                    class="inline-flex h-8 w-8 shrink-0 items-center justify-center rounded-[10px] text-[#9fb4cc] transition-colors duration-150 hover:bg-navycard hover:text-ice"
                    aria-label="Keluar"
                    title="Keluar"
                    onclick={logout}
                >
                    <Icon name="logout" class="h-4 w-4" />
                </button>
            </div>
            <p
                class="truncate pr-2 pl-[50px] text-[11px] leading-4 font-semibold text-[#9fb4cc]"
                title={user?.email ?? ""}
            >
                {user?.email ?? ""}
            </p>
        </div>
    </div>
</aside>
