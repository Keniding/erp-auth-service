import UserForm from '../../components/UserForm';

interface Props {
    user: { id: number; name: string; email: string };
}

export default function Edit({ user }: Props) {
    return (
        <main className="mx-auto max-w-3xl px-6 py-10 text-[#1b1b18]">
            <h1 className="mb-6 text-xl font-medium">Editar usuario</h1>
            <UserForm user={user} />
        </main>
    );
}
