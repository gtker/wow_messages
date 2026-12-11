# `MonsterMoveSpline`

Array of splines used in `SMSG_MONSTER_MOVE` for Vanilla/TBC/Wrath.
Consists of a `u32` with the amount of splines, followed by the destination (the last point of the path) as a `Vector3d`
(x, y, z as floats) and then the remaining `amount - 1` intermediate points as packed `u32` offsets.

The offsets are not absolute positions:

* In Vanilla (1.12) each offset is `destination - point`, so `point = destination - offset`.
* In TBC (2.4.3) and Wrath (3.3.5) each offset is `middle - point` where `middle = (start + destination) / 2` and
  `start` is the `spline_point` of the message, so `point = middle - offset`.

C functions for converting to and from the packed `u32`s would be:

```c
#include <math.h>
#include <stdint.h>

typedef struct {
    float x;
    float y;
    float z;
} Vector3d;

uint32_t to_packed_vector3d(Vector3d v)
{
    uint32_t packed = 0;
    /* vmangos rounds, while most other emulators truncate with (int32_t)(x / 0.25f). */
    packed |= ((uint32_t)lroundf(v.x * 4.0f) & 0x7FF);
    packed |= ((uint32_t)lroundf(v.y * 4.0f) & 0x7FF) << 11;
    packed |= ((uint32_t)lroundf(v.z * 4.0f) & 0x3FF) << 22;
    return packed;
}

/* Sign extends the lowest `bits` bits of `value`. */
static int32_t sign_extend(uint32_t value, int bits)
{
    uint32_t sign_bit = 1u << (bits - 1);
    value &= (1u << bits) - 1;
    return (int32_t)(value ^ sign_bit) - (int32_t)sign_bit;
}

Vector3d from_packed_vector3d(uint32_t p)
{
    Vector3d v;
    v.x = sign_extend(p, 11) * 0.25f;
    v.y = sign_extend(p >> 11, 11) * 0.25f;
    v.z = sign_extend(p >> 22, 10) * 0.25f;
    return v;
}
```
