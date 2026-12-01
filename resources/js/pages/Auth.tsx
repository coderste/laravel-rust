import { Form, Head, Link } from '@inertiajs/react';
import type { ComponentPropsWithoutRef } from 'react';

import laravel from '../../images/laravel.svg';
import sky from '../../images/sky.webp';

interface Props {
    mode: 'login' | 'register';
}

interface FieldProps extends Pick<ComponentPropsWithoutRef<'input'>, 'type' | 'autoComplete'> {
    name: string;
    label: string;
    error?: string;
}

function Field({ name, label, error, type = 'text', autoComplete }: FieldProps) {
    return (
        <div>
            <label htmlFor={name} className="mb-2 block text-sm font-medium">
                {label}
            </label>
            <input
                id={name}
                name={name}
                type={type}
                autoComplete={autoComplete}
                required
                aria-invalid={Boolean(error)}
                aria-describedby={error ? `${name}-error` : undefined}
                className="h-12 w-full rounded-lg border border-stone-300 bg-white px-3.5 outline-none transition focus:border-[#a9321e] focus:ring-2 focus:ring-[#a9321e]/20 aria-invalid:border-[#a9321e]"
            />
            {error && (
                <p id={`${name}-error`} role="alert" className="mt-2 text-sm text-[#a9321e]">
                    {error}
                </p>
            )}
        </div>
    );
}

export default function Auth({ mode }: Props) {
    const registering = mode === 'register';
    const title = registering ? 'Create an account' : 'Log in';
    const passwords = registering ? ['password', 'password_confirmation'] : ['password'];

    return (
        <main className="grid min-h-dvh bg-[#fbf9f6] text-[#211d1a] lg:grid-cols-2">
            <Head title={title} />
            <div className="flex flex-col px-6 py-8 sm:px-12 lg:px-14">
                <img src={laravel} alt="Laravel" className="h-8 w-auto self-start" />
                <div className="mx-auto flex w-full max-w-sm flex-1 flex-col justify-center py-12">
                    <h1 className="mb-8 font-serif text-5xl leading-none tracking-tight sm:text-6xl">{title}</h1>
                    <Form
                        key={mode}
                        action={registering ? '/register' : '/login'}
                        method="post"
                        disableWhileProcessing
                        resetOnError={passwords}
                        resetOnSuccess={passwords}
                        className="space-y-5"
                    >
                        {({ errors, processing }) => (
                            <>
                                {registering && (
                                    <Field name="name" label="Name" autoComplete="name" error={errors.name} />
                                )}
                                <Field
                                    name="email"
                                    label="Email address"
                                    type="email"
                                    autoComplete="email"
                                    error={errors.email}
                                />
                                <Field
                                    name="password"
                                    label="Password"
                                    type="password"
                                    autoComplete={registering ? 'new-password' : 'current-password'}
                                    error={errors.password}
                                />
                                {registering && (
                                    <Field
                                        name="password_confirmation"
                                        label="Confirm password"
                                        type="password"
                                        autoComplete="new-password"
                                        error={errors.password_confirmation}
                                    />
                                )}
                                <button
                                    type="submit"
                                    disabled={processing}
                                    className="mt-1 h-12 w-full rounded-lg bg-[#a9321e] px-4 text-sm font-semibold text-white transition hover:bg-[#882717] focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-[#a9321e] disabled:opacity-60"
                                >
                                    {processing ? (registering ? 'Creating account…' : 'Logging in…') : title}
                                </button>
                            </>
                        )}
                    </Form>
                    <p className="mt-7 text-center text-sm text-stone-600">
                        {registering ? 'Already have an account?' : 'New here?'}{' '}
                        <Link
                            href={registering ? '/login' : '/register'}
                            className="rounded-sm font-semibold text-[#a9321e] underline-offset-4 hover:underline focus-visible:outline-2 focus-visible:outline-offset-4"
                        >
                            {registering ? 'Log in' : 'Create an account'}
                        </Link>
                    </p>
                </div>
            </div>
            <div aria-hidden className="relative m-4 ml-0 hidden overflow-hidden rounded-2xl bg-[#231714] lg:block">
                <img src={sky} alt="" className="absolute inset-0 size-full object-cover" />
            </div>
        </main>
    );
}
