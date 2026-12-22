import { useForm } from '@inertiajs/react';

interface Props {
    photo?: { id: number; title: string; url: string };
}

export default function Form({ photo }: Props) {
    const form = useForm({ title: photo?.title ?? '', url: photo?.url ?? '' });

    return (
        <form
            className="mx-auto flex max-w-sm flex-col gap-3 p-6"
            onSubmit={(event) => {
                event.preventDefault();
                if (photo) form.put(`/photos/${photo.id}`);
                else form.post('/photos');
            }}
        >
            <input
                placeholder="Título"
                value={form.data.title}
                onChange={(e) => form.setData('title', e.target.value)}
            />
            {form.errors.title && <p>{form.errors.title}</p>}
            <input
                placeholder="URL de la imagen"
                value={form.data.url}
                onChange={(e) => form.setData('url', e.target.value)}
            />
            {form.errors.url && <p>{form.errors.url}</p>}
            <button disabled={form.processing}>Guardar</button>
        </form>
    );
}
