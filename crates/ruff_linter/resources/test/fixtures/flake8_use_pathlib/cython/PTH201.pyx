# PTH201: Path constructor with current directory
from pathlib import Path

Path(".")  # PTH201
Path("")  # PTH201

cdef void test_path_current():
    Path(".")  # PTH201
    Path("")  # PTH201

cpdef object test_path_current_cpdef():
    return Path(".")  # PTH201

# Cython pattern in cdef class
cdef class PathFactory:
    def create_current(self):
        return Path(".")  # PTH201

# Negative case: using Path with an explicit directory
path = Path("/some/directory")
