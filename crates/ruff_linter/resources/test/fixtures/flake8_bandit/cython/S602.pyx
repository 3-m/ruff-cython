# subprocess-popen-with-shell-equals-true in various contexts

import subprocess

# Python baseline
def py_fn():
    subprocess.Popen("ls", shell=True)  # S602

# cdef function
cdef void c_fn():
    subprocess.Popen("ls", shell=True)  # S602

# cpdef function
cpdef void cp_fn():
    subprocess.Popen("ls", shell=True)  # S602

# cdef class with method
cdef class MyClass:
    def method(self):
        subprocess.Popen("ls", shell=True)  # S602

# Negative
def ok_fn():
    subprocess.Popen("ls", shell=False)
