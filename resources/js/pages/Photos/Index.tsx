import { Link, router } from '@inertiajs/react';

interface Photo {
    id: number;
    title: string;
    url: string;
}

export default function Index({ photos }: { photos: Photo[] }) {
    return (
        <main className="mx-auto max-w-2xl p-6">
            <h1 className="text-xl font-medium">Fotos</h1>
            <Link href="/photos/create">Nueva foto</Link>
            <ul>
                {photos.map((photo) => (
                    <li key={photo.id} className="flex gap-3 py-2">
                        <Link href={`/photos/${photo.id}`}>{photo.title}</Link>
                        <Link href={`/photos/${photo.id}/edit`}>Editar</Link>
                        <button
                            type="button"
                            onClick={() => confirm('¿Eliminar?') && router.delete(`/photos/${photo.id}`)}
                        >
                            Eliminar
                        </button>
                    </li>
                ))}
            </ul>
        </main>
    );
}
