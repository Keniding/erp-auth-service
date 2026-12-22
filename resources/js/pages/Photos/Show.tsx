import { Link } from '@inertiajs/react';

export default function Show({ photo }: { photo: { title: string; url: string } }) {
    return (
        <main className="mx-auto max-w-sm p-6">
            <h1 className="text-xl font-medium">{photo.title}</h1>
            <img src={photo.url} alt={photo.title} />
            <Link href="/photos">Volver</Link>
        </main>
    );
}
