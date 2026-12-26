# PLW1510: subprocess-run-without-check

import subprocess

# Should fire: no check argument
subprocess.run(["ls", "nonexistent"])  # PLW1510

# Should fire: check argument not present
result = subprocess.run(["cmd"])  # PLW1510

# Valid: check=True
subprocess.run(["ls"], check=True)

# Valid: check=False (explicit)
subprocess.run(["ls"], check=False)

# Cython case: def function
def cython_subprocess_run():
    # Should fire: no check argument in function
    import subprocess
    subprocess.run(["ls"])  # PLW1510
    
    # Valid: check=True
    subprocess.run(["ls"], check=True)

# Cython case: cdef function
cdef void cython_cdef_subprocess_run():
    # Should fire: no check argument in cdef function
    subprocess.run(["ls"])  # PLW1510

# Cython case: cpdef function
cpdef void cython_cpdef_subprocess_run():
    # Should fire: no check argument in cpdef function
    subprocess.run(["cmd"])  # PLW1510

# Cython case: cdef class method
cdef class SubprocessRunner:
    def run_def(self):
        import subprocess
        subprocess.run(["ls"])  # PLW1510
    
    cpdef void run_cpdef(self):
        import subprocess
        subprocess.run(["cmd"])  # PLW1510
