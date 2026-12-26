# UP021: replace-universal-newlines
import subprocess

# Python baseline
subprocess.run(["ls"], universal_newlines=True)  # UP021
subprocess.run(["ls"], text=True)

# cdef function
cdef void cdef_run():
    subprocess.run(["ls"], universal_newlines=True)  # UP021

# cpdef function
cpdef void cpdef_run():
    subprocess.run(["ls"], universal_newlines=True)  # UP021

# In cdef class
cdef class SubprocessClass:
    cdef method(self):
        subprocess.run(["ls"], universal_newlines=True)  # UP021
    
    cpdef method2(self):
        subprocess.run(["ls"], universal_newlines=True)  # UP021
