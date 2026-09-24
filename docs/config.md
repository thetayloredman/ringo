# Ringo Configuration

Ringo, being a simple program, is configured with a few environment variables.

| Environment        | Type             | Default        | Description                                                                |
|--------------------|------------------|----------------|----------------------------------------------------------------------------|
| `RINGO_RINGS_FILE` | Path             | `./ringo.json` | The path to a JSON file Ringo will use to read and write ring information. |
| `RINGO_BIND_ADDR`  | String           | `localhost`    | The address Ringo should listen on.                                        |
| `RINGO_BIND_PORT`  | Unsigned integer | `8080`         | The port Ringo should listen on.                                           |

## Rings Format

The `RINGO_RINGS_FILE` follows the schema laid out in this section.

```ts
interface Ring {
    users: UserId[];
    room_id: RoomId;
}

type Config = Record<string, Ring>;
```

Deferring to the [Matrix specification] for [`UserId`] and [`RoomId`]. For
example:

```json
{
    "myRing": {
        "users": ["@a_cool:person.tld"],
        "room_id": "!r00m-in-time-and-space"
    }
}
```

[Matrix specification]: https://spec.matrix.org/v1.19
[`UserId`]: https://spec.matrix.org/v1.19/appendices/#user-identifiers
[`RoomId`]: https://spec.matrix.org/v1.19/appendices/#room-ids
