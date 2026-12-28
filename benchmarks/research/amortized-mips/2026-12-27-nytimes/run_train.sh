set -e
while [ ! -f sketch_4.npz ]; do sleep 2; done
OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=4 XLA_FLAGS='--xla_cpu_multi_thread_eigen=true intra_op_parallelism_threads=4' MPLCONFIGDIR=/tmp/mpl ../venv/bin/python apple27.py fit >applefit.log 2>&1
