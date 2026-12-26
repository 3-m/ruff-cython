# UP022: replace-stdout-stderr
# subprocess.run with stdout=PIPE, stderr=PIPE should use capture_output=True
import subprocess

# Python baseline: should fire
subprocess.run(["ls"], stdout=subprocess.PIPE, stderr=subprocess.PIPE)  # UP022

# Python baseline: should NOT fire
subprocess.run(["ls"], capture_output=True)

# cdef function: should fire
cdef void check_cdef():
    subprocess.run(["ls"], stdout=subprocess.PIPE, stderr=subprocess.PIPE)  # UP022

# cpdef function: should fire
cpdef void check_cpdef():
    subprocess.run(["ls"], stdout=subprocess.PIPE, stderr=subprocess.PIPE)  # UP022

# cdef class with methods
cdef class MyClass:
    # cdef method: should fire
    cdef void method_cdef(self):
        subprocess.run(["ls"], stdout=subprocess.PIPE, stderr=subprocess.PIPE)  # UP022
    
    # cpdef method: should fire
    cpdef void method_cpdef(self):
        subprocess.run(["ls"], stdout=subprocess.PIPE, stderr=subprocess.PIPE)  # UP022
    
    # def method: should fire
    def method_def(self):
        subprocess.run(["ls"], stdout=subprocess.PIPE, stderr=subprocess.PIPE)  # UP022

# Negative case: capture_output=False should not be modified, but still has stdout/stderr=PIPE
def negative_case():
    subprocess.run(["ls"], capture_output=False, stdout=subprocess.PIPE, stderr=subprocess.PIPE)  # UP022
