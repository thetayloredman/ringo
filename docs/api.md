# Ringo API

All instances of `user_id` and `room_id` in this API are given in the [Matrix
specification] for the [Common Identifier Format].

## `GET /{ring_id}/{user_id}/neighbors`

Retrieve the ring neighbors of a given user. Also returns `via=` servers for a
[Matrix URI].

```ts
interface Response {
	neighbors: [string, string];
	vias: [string, string, string];
}
```

## `GET /{ring_id}/{user_id}/format`

Retrieve a formatted bio segment for a given user.

| Query parameter | Description                                                                   |
|-----------------|-------------------------------------------------------------------------------|
| `ring_format`   | The ring format (one of `html`, `markdown`, or `text`) to return the text in. |

```ts
interface Response {
    text: string;
}
```

## `POST /{ring_id}/users`

**Not implemented yet.**

Add a user to the ring.

```ts
interface Request {
	user_id: string;
    index?: number;
}

interface Response {
	index: number;
}
```


## `GET /{ring_id}/users`

```ts
interface Response {
	users: string[];
	room_id: string[];
}
```

[Matrix URI]: https://spec.matrix.org/v1.19/appendices/#matrix-uri-scheme
[MXID]: https://spec.matrix.org/v1.19/appendices/#user-identifiers
