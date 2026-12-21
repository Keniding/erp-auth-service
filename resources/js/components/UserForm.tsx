import { Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

interface UserFormProps {
    user?: { id: number; name: string; email: string };
}

const inputClass =
    'w-full rounded-md border border-[#1b1b18]/15 bg-white px-3 py-2 text-sm outline-none focus:border-[#1b1b18]/40';

export default function UserForm({ user }: UserFormProps) {
    const editing = user !== undefined;
    const form = useForm({
        name: user?.name ?? '',
        email: user?.email ?? '',
        password: '',
    });

    function submit(event: FormEvent) {
        event.preventDefault();

        if (editing) {
            form.transform(({ name, email }) => ({ name, email }));
            form.put(`/users/${user.id}`);
        } else {
            form.post('/users');
        }
    }

    return (
        <form onSubmit={submit} className="flex max-w-md flex-col gap-4">
            <label className="flex flex-col gap-1 text-sm">
                Nombre
                <input
                    className={inputClass}
                    value={form.data.name}
                    onChange={(e) => form.setData('name', e.target.value)}
                />
                {form.errors.name && <span className="text-xs text-red-600">{form.errors.name}</span>}
            </label>

            <label className="flex flex-col gap-1 text-sm">
                Email
                <input
                    type="email"
                    className={inputClass}
                    value={form.data.email}
                    onChange={(e) => form.setData('email', e.target.value)}
                />
                {form.errors.email && <span className="text-xs text-red-600">{form.errors.email}</span>}
            </label>

            {!editing && (
                <label className="flex flex-col gap-1 text-sm">
                    Contraseña
                    <input
                        type="password"
                        className={inputClass}
                        value={form.data.password}
                        onChange={(e) => form.setData('password', e.target.value)}
                    />
                    {form.errors.password && (
                        <span className="text-xs text-red-600">{form.errors.password}</span>
                    )}
                </label>
            )}

            <div className="flex items-center gap-4">
                <button
                    type="submit"
                    disabled={form.processing}
                    className="rounded-md bg-[#1b1b18] px-4 py-2 text-sm text-white disabled:opacity-50"
                >
                    {editing ? 'Guardar cambios' : 'Crear usuario'}
                </button>
                <Link href="/users" className="text-sm text-[#706f6c] hover:underline">
                    Cancelar
                </Link>
            </div>
        </form>
    );
}
