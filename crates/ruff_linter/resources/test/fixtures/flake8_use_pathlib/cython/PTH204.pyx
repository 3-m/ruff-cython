# PTH204: os.path.getmtime
import os.path

filename = "filename"
os.path.getmtime("filename")  # PTH204
os.path.getmtime(filename)  # PTH204

cdef void test_getmtime():
    cdef str filename = "filename"
    os.path.getmtime("filename")  # PTH204
    os.path.getmtime(filename)  # PTH204

cpdef float test_getmtime_cpdef(str filename):
    return os.path.getmtime(filename)  # PTH204

# cdef class with method calling getmtime
cdef class MtimeChecker:
    def check(self, filename):
        return os.path.getmtime(filename)  # PTH204

