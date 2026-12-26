# PTH207: glob
import glob

pattern = "*.py"
glob.glob(pattern)  # PTH207

cdef void test_glob():
    cdef str pattern = "*.py"
    glob.glob(pattern)  # PTH207

cpdef list test_glob_cpdef(str pattern):
    return glob.glob(pattern)  # PTH207

# cdef class with method calling glob
cdef class GlobSearcher:
    def search(self, pattern):
        return glob.glob(pattern)  # PTH207
