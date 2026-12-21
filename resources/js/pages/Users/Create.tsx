import UserForm from '../../components/UserForm';

export default function Create() {
    return (
        <main className="mx-auto max-w-3xl px-6 py-10 text-[#1b1b18]">
            <h1 className="mb-6 text-xl font-medium">Nuevo usuario</h1>
            <UserForm />
        </main>
    );
}
