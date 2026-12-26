# PTH208: os.listdir
import os

dirname = "."
os.listdir(dirname)  # PTH208
os.listdir(".")  # PTH208

cdef void test_listdir():
    cdef str dirname = "."
    os.listdir(dirname)  # PTH208
    os.listdir(".")  # PTH208

cpdef list test_listdir_cpdef(str dirname):
    return os.listdir(dirname)  # PTH208

# cdef class with method calling os.listdir
cdef class DirLister:
    def list_dir(self, dirname):
        return os.listdir(dirname)  # PTH208
