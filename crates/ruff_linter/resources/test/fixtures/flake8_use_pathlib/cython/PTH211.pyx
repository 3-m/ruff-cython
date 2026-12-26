# PTH211: os.symlink
import os

target = "target"
link = "link"
os.symlink(target, link)  # PTH211

cdef void test_symlink():
    cdef str target = "target"
    cdef str link = "link"
    os.symlink(target, link)  # PTH211

cpdef void test_symlink_cpdef(str target, str link):
    os.symlink(target, link)  # PTH211

# cdef class with method calling symlink
cdef class SymlinkCreator:
    def create(self, target, link):
        os.symlink(target, link)  # PTH211
