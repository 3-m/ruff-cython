# start-process-with-partial-path in various contexts

import subprocess

# Python baseline
def py_fn():
    subprocess.run("ls")  # S607

# cdef function
cdef void c_fn():
    subprocess.run("ls")  # S607

# cpdef function
cpdef void cp_fn():
    subprocess.run("ls")  # S607

# cdef class with method
cdef class MyClass:
    def method(self):
        subprocess.run("ls")  # S607

# Negative
def ok_fn():
    subprocess.run("/bin/ls")
