# Tables

Things you look up and never remember.

## Squares and their numbers

```drawing numbering
```

## ASCII

{ix:ASCII}Every letter and its number. To get the hexadecimal number, add the row and the column.

```html
@@ASCII@@
```

32 is the space. Between a capital and its small letter there are always exactly 32.

## Powers of two

<div class="wide" markdown="1">

| n | 2 to the power of n | Square | | n | 2 to the power of n | Square |
|---|---|---|---|---|---|---|
| 0 | 1 | a1 | | 16 | 65,536 | a3 |
| 1 | 2 | b1 | | 20 | 1,048,576 (1 Mi) | e3 |
| 2 | 4 | c1 | | 24 | 16,777,216 | a4 |
| 3 | 8 | d1 | | 30 | 1,073,741,824 (1 Gi) | g4 |
| 4 | 16 | e1 | | 31 | 2,147,483,648 | h4 |
| 7 | 128 | h1 | | 32 | 4,294,967,296 | a5 |
| 8 | 256 | a2 | | 40 | 1,099,511,627,776 (1 Ti) | a6 |
| 10 | 1,024 (1 Ki) | c2 | | 62 | 4,611,686,018,427,387,904 | g8 |
| 12 | 4,096 | e2 | | 63 | 9,223,372,036,854,775,808 | h8 |

</div>

## Hexadecimal digits

| Hex | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | a | b | c | d | e | f |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Decimal | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 |

## Useful boards

```pwny id=usefulboards part
book board RANK_1 = {a1, b1, c1, d1, e1, f1, g1, h1};    // RANK_1 << 8 is rank 2, ...
book board FILE_A = {a1, a2, a3, a4, a5, a6, a7, a8};    // FILE_A << 1 is file b, ...
book board LIGHT = underpromote 0x55aa_55aa_55aa_55aa to board;
book board DIAGONAL = {a1, b2, c3, d4, e5, f6, g7, h8};
book board CENTER = {d4, e4, d5, e5};
book board EDGE = RANK_1 | (RANK_1 << 56) | FILE_A | (FILE_A << 7);
```

```boards pre=usefulboards nocode
RANK_1 | RANK_1
FILE_A | FILE_A
LIGHT | LIGHT
DIAGONAL | DIAGONAL
CENTER | CENTER
EDGE | EDGE
```
