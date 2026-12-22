# SPDX-License-Identifier: GPL-3.0-or-later
# Executed together with frames.py. No checkpoints or publication on a short read.
from borg.compress import CompressionSpec
path, expected, device, name, spec, wait = sys.argv[1:]
require(len(expected) == 64 and not os.path.islink(path) and not os.path.islink(os.path.join(path, "config")))
with Repository(path, exclusive=True, lock_wait=int(wait), append_only=True) as repo:
    require(repo.id.hex() == expected)
    manifest, key = Manifest.load(repo, (Manifest.Operation.WRITE,))
    key.compressor = CompressionSpec(spec).compressor
    with Cache(repo, key, manifest, lock_wait=int(wait)) as cache:
        archive = Archive(repo, key, manifest, name, cache=cache, create=True,
                          checkpoint_interval=0)
        cp = ChunksProcessor(cache=cache, key=key, add_item=archive.add_item,
                             write_checkpoint=archive.write_checkpoint,
                             checkpoint_interval=0, rechunkify=False)
        chunker = get_chunker(*CHUNKER_PARAMS, seed=key.chunk_seed, sparse=False)
        volume = receive(archive, cp, cache, chunker)
        archive.save(additional_metadata={"hostname": device})
        print(archive.stats.nfiles, volume)
