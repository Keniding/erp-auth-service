import { Link } from '@inertiajs/react';

interface Props {
    user: {
        id: number;
        name: string;
        email: string;
        email_verified_at: string | null;
        created_at: string;
        updated_at: string;
    };
}

export default function Show({ user }: Props) {
    return (
        <main className="mx-auto max-w-3xl px-6 py-10 text-[#1b1b18]">
            <div className="mb-6 flex items-center justify-between">
                <h1 className="text-xl font-medium">{user.name}</h1>
                <Link href={`/users/${user.id}/edit`} className="rounded-md bg-[#1b1b18] px-4 py-2 text-sm text-white">
                    Editar
                </Link>
            </div>

            <dl className="grid grid-cols-[10rem_1fr] gap-y-2 text-sm">
                <dt className="text-[#706f6c]">Email</dt>
                <dd>{user.email}</dd>
                <dt className="text-[#706f6c]">Verificado</dt>
                <dd>{user.email_verified_at ?? 'No verificado'}</dd>
                <dt className="text-[#706f6c]">Creado</dt>
                <dd>{user.created_at}</dd>
                <dt className="text-[#706f6c]">Actualizado</dt>
                <dd>{user.updated_at}</dd>
            </dl>

            <Link href="/users" className="mt-8 inline-block text-sm text-[#706f6c] hover:underline">
                ← Volver a usuarios
            </Link>
        </main>
    );
}
