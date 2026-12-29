<script lang="ts">
    import { Link } from "@inertiajs/svelte";

    import ButtonLink from "@/components/atoms/ButtonLink.svelte";
    import Icon from "@/components/atoms/Icon.svelte";
    import StatusBadge from "@/components/molecules/StatusBadge.svelte";
    import { formatDateTime, initials } from "@/lib/format";
    import type { DashboardStats, Inquiry } from "@/types";

    interface Props {
        stats: DashboardStats;
        recent_inquiries: Inquiry[];
    }

    let { stats, recent_inquiries }: Props = $props();

    const modules = $derived([
        {
            label: "Pengalaman",
            count: stats.experiences,
            href: "/experiences",
            icon: "briefcase",
            note: "",
            span: "lg:col-span-4",
        },
        {
            label: "Proyek",
            count: stats.projects,
            href: "/projects",
            icon: "folder",
            note: `${stats.featured_projects} unggulan`,
            span: "lg:col-span-4",
        },
        {
            label: "Tools",
            count: stats.tools,
            href: "/skills/tools",
            icon: "code",
            note: `${stats.skill_categories} kategori`,
            span: "lg:col-span-4",
        },
        {
            label: "Kategori keterampilan",
            count: stats.skill_categories,
            href: "/skills/categories",
            icon: "layers",
            note: "",
            span: "lg:col-span-6",
        },
        {
            label: "Pendidikan",
            count: stats.educations,
            href: "/educations",
            icon: "graduation",
            note: "",
            span: "lg:col-span-2",
        },
        {
            label: "Sertifikasi",
            count: stats.certifications,
            href: "/certifications",
            icon: "badge-check",
            note: "",
            span: "lg:col-span-2",
        },
        {
            label: "Kontak",
            count: stats.contacts,
            href: "/contacts",
            icon: "globe",
            note: "",
            span: "col-span-2 lg:col-span-2",
        },
    ]);

    const totalEntries = $derived(
        modules.reduce((total, row) => total + row.count, 0),
    );

    const queue = $derived([
        {
            label: "Belum dibaca",
            count: stats.inquiries.unread,
            bar: "bg-flag",
            swatch: "bg-flag",
            flag: true,
        },
        {
            label: "Sudah dibaca",
            count: stats.inquiries.read,
            bar: "bg-status-read",
            swatch: "bg-status-read",
            flag: false,
        },
        {
            label: "Sudah dibalas",
            count: stats.inquiries.replied,
            bar: "bg-positive",
            swatch: "bg-positive",
            flag: false,
        },
        {
            label: "Diarsipkan",
            count: stats.inquiries.archived,
            bar: "bg-status-archived",
            swatch: "bg-status-archived",
            flag: false,
        },
    ]);

    const totalInquiries = $derived(
        queue.reduce((total, item) => total + item.count, 0),
    );
</script>

{#snippet eyebrow(label: string, tone: "deep" | "light")}
    <p class="eyebrow {tone === 'deep' ? 'text-skyblue' : 'text-brand'}">
        <span aria-hidden="true">{"</>"}</span>
        {label}
    </p>
{/snippet}

<div class="grid grid-cols-2 gap-4 lg:grid-cols-12">
    <section
        class="col-span-2 flex flex-col justify-between gap-6 rounded-[20px] border-0 border-navyline bg-navy p-6 lg:col-span-8 lg:p-7"
    >
        <div>
            {@render eyebrow("Dashboard", "deep")}
            <h1
                class="mt-3 font-display text-[34px] leading-[1.05] font-semibold tracking-[-0.01em] text-ice text-balance sm:text-[44px]"
            >
                Arsip portofolio &amp; pesan masuk
            </h1>
            <p
                class="mt-3 max-w-[52ch] text-[15px] leading-6 font-medium text-icebody"
            >
                Kelola isi portofolio dan tindak lanjuti pesan masuk.
            </p>
        </div>
        <div class="flex flex-wrap items-center gap-2">
            <ButtonLink
                href="/projects/create"
                variant="primary"
                size="md"
                class="focus-visible:outline-skyblue"
            >
                <Icon name="plus" class="h-4 w-4" />
                Proyek baru
            </ButtonLink>
            <ButtonLink
                href="/inquiries"
                variant="ondark"
                size="md"
                class="focus-visible:outline-skyblue"
            >
                <Icon name="inbox" class="h-4 w-4" />
                Kotak masuk
            </ButtonLink>
        </div>
    </section>

    <section
        class="col-span-2 flex flex-col justify-center gap-2 rounded-[20px] border border-navyline bg-navycard p-6 lg:col-span-4 lg:p-7"
    >
        {@render eyebrow("Isi arsip", "deep")}
        <p
            class="font-display text-[84px] leading-[0.9] font-semibold tracking-[-0.02em] text-ice tabular-nums"
        >
            {totalEntries}
        </p>
        <p class="text-[13px] leading-5 font-semibold text-icebody">
            entri di {modules.length} modul
        </p>
    </section>

    {#each modules as tile}
        <Link
            href={tile.href}
            class="group col-span-1 flex flex-col justify-between gap-4 rounded-2xl border-0 border-line bg-card p-4 transition-[border-color,background-color,box-shadow] duration-150 hover:border-brand/50 hover:shadow-[0_10px_28px_rgba(14,35,64,0.08)] lg:p-5 {tile.span}"
        >
            <div class="flex items-start justify-between">
                <span
                    class="flex h-9 w-9 items-center justify-center rounded-[10px] bg-raised text-brand"
                >
                    <Icon name={tile.icon} class="h-[18px] w-[18px]" />
                </span>
                <Icon
                    name="arrow-right"
                    class="mt-1 h-4 w-4 text-mute transition-[color,transform] duration-150 group-hover:translate-x-0.5 group-hover:text-brand"
                />
            </div>
            <div>
                <p
                    class="font-display text-[30px] leading-none font-semibold text-ink tabular-nums lg:text-[36px]"
                >
                    {tile.count}
                </p>
                <div class="mt-2 flex flex-wrap items-center gap-x-2 gap-y-1">
                    <p
                        class="text-[13px] leading-5 font-bold text-ink lg:text-[14px]"
                    >
                        {tile.label}
                    </p>
                    {#if tile.note}
                        <span
                            class="rounded-full bg-raised px-2 py-0.5 text-[11px] leading-4 font-bold text-chipink"
                        >
                            {tile.note}
                        </span>
                    {/if}
                </div>
            </div>
        </Link>
    {/each}

    <section
        class="col-span-2 flex flex-col gap-5 rounded-[20px] border-0 border-line bg-card p-5 lg:col-span-12 lg:p-6 xl:col-span-4"
        aria-labelledby="inbox-status-title"
    >
        <h2 id="inbox-status-title" class="sr-only">Status kotak masuk</h2>
        {@render eyebrow("Kotak masuk", "light")}
        <div>
            <div
                class="flex h-2.5 w-full overflow-hidden rounded-full bg-raised"
                role="img"
                aria-label="Komposisi status {totalInquiries} pesan masuk"
            >
                {#each queue as item}
                    {#if item.count > 0}
                        <span
                            class="{item.bar} h-full"
                            style={`width: ${(item.count / Math.max(totalInquiries, 1)) * 100}%`}
                        ></span>
                    {/if}
                {/each}
            </div>

            <dl
                class="mt-4 grid grid-cols-2 gap-x-6 gap-y-4 sm:grid-cols-4 xl:grid-cols-2"
            >
                {#each queue as item}
                    <div>
                        <dt
                            class="flex items-center gap-2 text-[13px] leading-4 font-bold text-sub"
                        >
                            <span
                                class="h-2 w-2 shrink-0 rounded-[3px] {item.count ===
                                0
                                    ? 'border border-rule-strong bg-transparent'
                                    : item.swatch}"
                                aria-hidden="true"
                            ></span>
                            {item.label}
                        </dt>
                        <dd
                            class="mt-2 flex h-8 items-center font-display text-[28px] leading-none font-semibold tabular-nums {item.count ===
                            0
                                ? 'text-mute'
                                : 'text-ink'}"
                        >
                            {#if item.flag && item.count > 0}
                                <span
                                    class="inline-flex h-8 min-w-8 items-center justify-center rounded-[10px] bg-flag px-2 text-[22px] leading-none text-navy"
                                >
                                    {item.count}
                                </span>
                            {:else}
                                {item.count}
                            {/if}
                        </dd>
                    </div>
                {/each}
            </dl>
        </div>
        <Link
            href="/inquiries"
            class="group mt-auto inline-flex items-center gap-1.5 self-start rounded-lg text-[13px] leading-5 font-bold text-brand hover:underline hover:decoration-brand/50 hover:underline-offset-4"
        >
            Semua pesan
            <Icon
                name="arrow-right"
                class="h-4 w-4 transition-transform duration-150 group-hover:translate-x-0.5"
            />
        </Link>
    </section>

    <section
        class="col-span-2 flex flex-col rounded-[20px] border-0 border-line bg-card p-5 lg:col-span-12 lg:p-6 xl:col-span-8"
        aria-labelledby="recent-title"
    >
        <div class="flex flex-wrap items-center justify-between gap-3">
            {@render eyebrow("Pesan terbaru", "light")}
            <p class="text-xs leading-4 font-semibold text-mute tabular-nums">
                {recent_inquiries.length} dari {totalInquiries} pesan
            </p>
        </div>

        {#if recent_inquiries.length === 0}
            <p class="py-10 text-center text-[13px] font-semibold text-mute">
                Belum ada pesan masuk.
            </p>
        {:else}
            <ul class="mt-3 divide-y divide-rule">
                {#each recent_inquiries as inquiry}
                    {@const unread = inquiry.status === "unread"}
                    <li class="flex items-center gap-3 py-3">
                        <span
                            class="hidden h-9 w-9 shrink-0 items-center justify-center rounded-full bg-raised text-[11px] font-extrabold text-chipink sm:flex {unread
                                ? 'ring-2 ring-flag ring-offset-2 ring-offset-card'
                                : ''}"
                            aria-hidden="true"
                        >
                            {initials(inquiry.sender_name)}
                        </span>
                        <div class="min-w-0 flex-1">
                            <div class="flex min-w-0 items-center gap-2">
                                <span
                                    class="truncate text-[14px] leading-5 font-bold text-ink"
                                >
                                    {inquiry.sender_name}
                                </span>
                                <span
                                    class="hidden truncate text-xs leading-4 font-semibold text-mute min-[1400px]:inline"
                                >
                                    {inquiry.sender_email}
                                </span>
                            </div>
                            <p
                                class="mt-0.5 line-clamp-2 text-[13px] leading-5 font-semibold text-sub sm:line-clamp-1"
                            >
                                {inquiry.subject || "(tanpa subjek)"}
                            </p>
                            <div
                                class="mt-1.5 flex flex-wrap items-center gap-x-2 gap-y-1 xl:hidden"
                            >
                                <StatusBadge status={inquiry.status} />
                                <span
                                    class="text-xs leading-4 font-semibold text-mute tabular-nums"
                                >
                                    {formatDateTime(inquiry.created_at)}
                                </span>
                            </div>
                        </div>
                        <div class="hidden shrink-0 xl:block">
                            <StatusBadge status={inquiry.status} />
                        </div>
                        <span
                            class="hidden w-[120px] shrink-0 text-right text-xs leading-4 font-semibold whitespace-nowrap text-mute tabular-nums xl:block"
                        >
                            {formatDateTime(inquiry.created_at)}
                        </span>
                        <Link
                            href={`/inquiries/${inquiry.id}`}
                            aria-label={`Buka pesan dari ${inquiry.sender_name}`}
                            class="inline-flex h-9 w-9 shrink-0 items-center justify-center gap-1 rounded-[10px] bg-raised text-chipink transition-colors duration-150 hover:bg-flag hover:text-navy xl:w-auto xl:px-3"
                        >
                            <span
                                class="hidden text-[13px] font-bold xl:inline"
                            >
                                Buka
                            </span>
                            <Icon name="arrow-right" class="h-4 w-4" />
                        </Link>
                    </li>
                {/each}
            </ul>
        {/if}
    </section>
</div>
