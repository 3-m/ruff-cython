# parse_options: {"mode": "cython"}
p = &x
q = &arr[0]
r = &obj.field
s = & &x
t = f(&x, &y)
u = &x + 1
cdef void **pp = &p
