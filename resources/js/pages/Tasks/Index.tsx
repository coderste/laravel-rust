import { Form, Head, Link, usePage } from '@inertiajs/react';

import laravel from '../../../images/laravel.svg';

const columns = [
    { status: 'todo', label: 'To do', dot: 'bg-stone-400', empty: 'Add a task to get started.' },
    { status: 'in_progress', label: 'In progress', dot: 'bg-amber-500', empty: 'Move a task here when you start it.' },
    { status: 'done', label: 'Done', dot: 'bg-emerald-600', empty: 'Completed tasks will appear here.' },
] as const;

type Status = (typeof columns)[number]['status'];

interface Task {
    id: number;
    title: string;
    notes: string | null;
    status: Status;
}

const fieldClass =
    'w-full rounded-lg border border-stone-300 bg-white px-3 py-2.5 text-sm outline-none focus:border-[#a9321e] focus:ring-2 focus:ring-[#a9321e]/20';

export default function TaskBoard({ tasks }: { tasks: Task[] }) {
    const { notice } = usePage().flash;

    return (
        <div className="min-h-dvh bg-[#fbf9f6] text-stone-900">
            <Head title="Task board" />
            <header className="border-b border-stone-200 bg-white">
                <nav
                    aria-label="Main"
                    className="mx-auto flex max-w-7xl items-center justify-between px-5 py-4 sm:px-8"
                >
                    <Link href="/" className="inline-flex items-center gap-3 text-sm font-medium hover:underline">
                        <img src={laravel} alt="" className="h-6 w-auto" />
                        Home
                    </Link>
                    <Form action="/logout" method="post" disableWhileProcessing>
                        <button type="submit" className="text-sm font-medium hover:underline">
                            Log out
                        </button>
                    </Form>
                </nav>
            </header>

            <main className="mx-auto max-w-7xl px-5 pt-10 pb-16 sm:px-8 sm:pt-14">
                <div className="mb-7 flex flex-wrap items-end justify-between gap-3">
                    <h1 className="font-serif text-5xl leading-none tracking-tight sm:text-6xl">Task board</h1>
                    <p role="status" className="text-sm font-medium text-emerald-800">
                        {typeof notice === 'string' ? notice : ''}
                    </p>
                </div>

                <Form
                    action="/tasks"
                    method="post"
                    disableWhileProcessing
                    resetOnSuccess
                    options={{ preserveScroll: true }}
                    className="mb-8 rounded-2xl border border-stone-200 bg-white p-5 sm:p-6"
                >
                    {({ errors, processing }) => (
                        <div className="grid items-start gap-4 lg:grid-cols-[1fr_1.5fr_auto]">
                            <div>
                                <label htmlFor="title" className="mb-2 block text-sm font-medium">
                                    Task name
                                </label>
                                <input
                                    id="title"
                                    name="title"
                                    required
                                    maxLength={120}
                                    placeholder="e.g. Review the release notes"
                                    aria-invalid={Boolean(errors.title)}
                                    aria-describedby={errors.title ? 'title-error' : undefined}
                                    className={fieldClass}
                                />
                                {errors.title && (
                                    <p id="title-error" role="alert" className="mt-1.5 text-sm text-[#a9321e]">
                                        {errors.title}
                                    </p>
                                )}
                            </div>
                            <div>
                                <label htmlFor="notes" className="mb-2 block text-sm font-medium">
                                    Notes <span className="font-normal text-stone-500">(optional)</span>
                                </label>
                                <textarea
                                    id="notes"
                                    name="notes"
                                    rows={1}
                                    maxLength={2000}
                                    aria-invalid={Boolean(errors.notes)}
                                    aria-describedby={errors.notes ? 'notes-error' : undefined}
                                    className={`${fieldClass} block min-h-[42px]`}
                                />
                                {errors.notes && (
                                    <p id="notes-error" role="alert" className="mt-1.5 text-sm text-[#a9321e]">
                                        {errors.notes}
                                    </p>
                                )}
                            </div>
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded-lg bg-[#a9321e] px-5 py-2.5 text-sm font-semibold text-white hover:bg-[#882717] disabled:opacity-60 lg:mt-7"
                            >
                                {processing ? 'Adding…' : 'Add task'}
                            </button>
                        </div>
                    )}
                </Form>

                <div className="grid gap-4 lg:grid-cols-3">
                    {columns.map(({ status, label, dot, empty }) => {
                        const items = tasks.filter((task) => task.status === status);

                        return (
                            <section
                                key={status}
                                aria-labelledby={status}
                                className="min-w-0 rounded-2xl border border-stone-200 bg-[#f2eee8] p-4"
                            >
                                <div className="mb-4 flex items-center gap-2.5 px-1">
                                    <span aria-hidden className={`size-2 rounded-full ${dot}`} />
                                    <h2 id={status} className="font-semibold">
                                        {label}
                                    </h2>
                                    <span className="ml-auto text-sm tabular-nums text-stone-600">{items.length}</span>
                                </div>
                                {items.length ? (
                                    <ul className="space-y-3">
                                        {items.map((task) => (
                                            <TaskCard key={task.id} task={task} />
                                        ))}
                                    </ul>
                                ) : (
                                    <p className="rounded-xl border border-dashed border-stone-300 px-4 py-6 text-center text-sm text-stone-600">
                                        {empty}
                                    </p>
                                )}
                            </section>
                        );
                    })}
                </div>
            </main>
        </div>
    );
}

function TaskCard({ task }: { task: Task }) {
    const path = `/tasks/${task.id}`;

    return (
        <li className="rounded-xl border border-stone-200 bg-white p-4">
            <h3 className="font-semibold break-words">{task.title}</h3>
            {task.notes && <p className="mt-2 text-sm break-words whitespace-pre-wrap text-stone-600">{task.notes}</p>}
            <div className="mt-4 flex flex-wrap items-center justify-between gap-2 border-t border-stone-100 pt-3">
                <Form
                    action={path}
                    method="patch"
                    disableWhileProcessing
                    options={{ preserveScroll: true }}
                    className="flex gap-2"
                >
                    <select
                        name="status"
                        defaultValue={task.status}
                        aria-label={`Status for ${task.title}`}
                        className="max-w-36 rounded-md border border-stone-300 bg-white px-2 py-1.5 text-xs"
                    >
                        {columns.map(({ status, label }) => (
                            <option key={status} value={status}>
                                {label}
                            </option>
                        ))}
                    </select>
                    <button type="submit" className="rounded-md border border-stone-300 px-2 text-xs hover:bg-stone-50">
                        Move
                    </button>
                </Form>
                <Form
                    action={path}
                    method="delete"
                    disableWhileProcessing
                    options={{ preserveScroll: true }}
                    onBefore={() => window.confirm(`Delete “${task.title}”?`)}
                >
                    <button type="submit" className="px-1 py-1.5 text-xs text-[#a9321e] hover:underline">
                        Delete
                    </button>
                </Form>
            </div>
        </li>
    );
}
