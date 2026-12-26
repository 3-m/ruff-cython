# PLW1509: subprocess-popen-preexec-fn

import subprocess
import os

# Should fire: preexec_fn is used
process = subprocess.Popen(["ls"], preexec_fn=os.setsid)  # PLW1509

# Valid: no preexec_fn
process3 = subprocess.Popen(["ls"])

# Valid: preexec_fn=None is OK (explicitly no preexec_fn)
process4 = subprocess.Popen(["ls"], preexec_fn=None)

# Cython case: def function
def cython_subprocess():
    # Should fire: preexec_fn in function
    import subprocess, os
    process = subprocess.Popen(["ls"], preexec_fn=os.setsid)  # PLW1509
    
    # Valid: no preexec_fn
    process2 = subprocess.Popen(["ls"])

# Cython case: cdef function
cdef void cython_cdef_subprocess():
    # Should fire: preexec_fn in cdef function
    cdef object process
    process = subprocess.Popen(["ls"], preexec_fn=os.setsid)  # PLW1509

# Cython case: cpdef function (using os.setsid instead of lambda to avoid closure issue)
cpdef void cython_cpdef_subprocess():
    # Should fire: preexec_fn in cpdef function
    cdef object process
    process = subprocess.Popen(["cmd"], preexec_fn=os.setsid)  # PLW1509

# Cython case: cdef class method
cdef class SubprocessHandler:
    def run_def(self):
        import subprocess, os
        process = subprocess.Popen(["ls"], preexec_fn=os.setsid)  # PLW1509
    
    cpdef void run_cpdef(self):
        import subprocess, os
        process = subprocess.Popen(["cmd"], preexec_fn=os.setsid)  # PLW1509
