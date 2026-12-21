import { Link, router } from '@inertiajs/react';

interface User {
    id: number;
    name: string;
    email: string;
}

interface Props {
    users: User[];
}

export default function Index({ users }: Props) {
    function destroy(user: User) {
        if (confirm(`¿Eliminar a ${user.name}?`)) {
            router.delete(`/users/${user.id}`);
        }
    }

    return (
        <main className="mx-auto max-w-3xl px-6 py-10 text-[#1b1b18]">
            <div className="mb-6 flex items-center justify-between">
                <h1 className="text-xl font-medium">Usuarios</h1>
                <Link href="/users/create" className="rounded-md bg-[#1b1b18] px-4 py-2 text-sm text-white">
                    Nuevo usuario
                </Link>
            </div>

            <table className="w-full text-left text-sm">
                <thead className="border-b border-[#1b1b18]/10 text-[#706f6c]">
                    <tr>
                        <th className="py-2 font-normal">Nombre</th>
                        <th className="py-2 font-normal">Email</th>
                        <th className="py-2" />
                    </tr>
                </thead>
                <tbody>
                    {users.map((user) => (
                        <tr key={user.id} className="border-b border-[#1b1b18]/5">
                            <td className="py-2">
                                <Link href={`/users/${user.id}`} className="hover:underline">
                                    {user.name}
                                </Link>
                            </td>
                            <td className="py-2 text-[#706f6c]">{user.email}</td>
                            <td className="flex justify-end gap-4 py-2">
                                <Link href={`/users/${user.id}/edit`} className="hover:underline">
                                    Editar
                                </Link>
                                <button onClick={() => destroy(user)} className="text-red-600 hover:underline">
                                    Eliminar
                                </button>
                            </td>
                        </tr>
                    ))}
                    {users.length === 0 && (
                        <tr>
                            <td colSpan={3} className="py-6 text-center text-[#706f6c]">
                                No hay usuarios.
                            </td>
                        </tr>
                    )}
                </tbody>
            </table>
        </main>
    );
}
