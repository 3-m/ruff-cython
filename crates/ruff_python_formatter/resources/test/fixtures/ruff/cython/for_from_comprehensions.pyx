cdef int n, i, step

items = [i for i from 0 <= i < n by step if i != 2]
short = {i for 0 < i <= n}
mapping = {i: i for i from n > i >= 0 by 1}
values = (i for 0 <= i < n)
consume(i for i from 0 <= i < n)
nested = [(i, j) for i from 0 <= i < n for j from 0 <= j < i if i != j]
conditional = [
    i
    for i from (start if flag else 0) <= i < (stop if flag else n)
    by (step if flag else 1)
]
commented = [
    i
    for i  # preserve this between the target and `from`
    from 0 <= i < n
]
