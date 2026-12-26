# PTH205: os.path.getctime
import os.path

filename = "filename"
os.path.getctime("filename")  # PTH205
os.path.getctime(filename)  # PTH205

cdef void test_getctime():
    cdef str filename = "filename"
    os.path.getctime("filename")  # PTH205
    os.path.getctime(filename)  # PTH205

cpdef float test_getctime_cpdef(str filename):
    return os.path.getctime(filename)  # PTH205

# cdef class with method calling getctime
cdef class CtimeChecker:
    def check(self, filename):
        return os.path.getctime(filename)  # PTH205

