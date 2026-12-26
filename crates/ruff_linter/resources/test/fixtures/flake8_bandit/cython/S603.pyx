# subprocess-without-shell-equals-true in various contexts

import subprocess

# Python baseline
def py_fn():
    cmd = input()
    subprocess.run(cmd, shell=False)  # S603

# cdef function
cdef void c_fn():
    cmd = input()
    subprocess.run(cmd, shell=False)  # S603

# cpdef function
cpdef void cp_fn():
    cmd = input()
    subprocess.run(cmd, shell=False)  # S603

# cdef class with method
cdef class MyClass:
    def method(self):
        cmd = input()
        subprocess.run(cmd, shell=False)  # S603

# Negative
def ok_fn():
    subprocess.run("ls", shell=False)
