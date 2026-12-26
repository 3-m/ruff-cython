# PTH118: os.path.join
import os.path
from pathlib import Path

p = "/foo"
q = "bar"
os.path.join(p, q)  # PTH118

# Cython context
cdef void test_join():
    cdef str p = "/foo"
    cdef str q = "bar"
    os.path.join(p, q)  # PTH118

cpdef str test_join_cpdef(str p, str q):
    return os.path.join(p, q)  # PTH118

# Cython pattern in cdef class
cdef class PathJoiner:
    def join(self, str p, str q):
        return os.path.join(p, q)  # PTH118

# Negative case: using pathlib instead
path = Path(p) / q
