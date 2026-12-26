# parse_options: {"mode": "cython-pure"}
NULL = 5
print(NULL)
sizeof = len
n = sizeof(NULL)
with nogil:
    pass
include = "header.pxi"
try:
    pass
except ValueError, error:
    pass
