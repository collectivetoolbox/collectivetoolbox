When requested to use this skill to describe a binary format, please include a
clear annotated illustration, like this:

ff d8 ff e0 00 10 4a 46 49 46 00 01 01 00 00 01
                  J  F  I  F
[1]               [2]         [3]
-----------------------------------------------
00 01 00 00 ff e1 0d 4e 45 78 69 66 00 00 49 49
                     N  E  x  i  f        I  I
                     [4]            [5]
-----------------------------------------------

- [1]: Magic bytes
- [2]: Format name
- [3]: Metadata block
...

or

44 63 4d 4d 00 d7 e4 f8 3d ff 7d 40 41 82 ce 1a
D  c  M  M              =     }  @  A
[1]            [2]
-----------------------------------------------
1a b2 2a f3 ba f4 90 8a 81 fe 88 80 80 a1 94 bc
      *        [3...]         [4]
-----------------------------------------------

- [1] Format name
- [2] UUID
- [3] One of Dc 123 "Foo", 456 "Bar", or f789 "Baz", repeated up to 3 times. If
      this is Dc 456 "Bar", its syntax rule `~ [pin_description] | 641`  must be
      followed.
- [4] Dc 543 "Qux".

Note: These examples are only illustrative and do not represent real Dcs or
format layouts. The columns may be wider than shown here as appropriate for
clarity; favor breaking lines on logical segment boundaries.
