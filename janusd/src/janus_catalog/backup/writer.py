# SPDX-License-Identifier: GPL-3.0-or-later
# Executed together with frames.py. No checkpoints or publication on a short read.
path, expected, device, name = sys.argv[1:]
with Repository(path, exclusive=True, lock_wait=30, append_only=True) as repo:
    require(repo.id.hex() == expected)
    manifest, key = Manifest.load(repo, (Manifest.Operation.WRITE,))
    with Cache(repo, key, manifest, lock_wait=10) as cache:
        archive = Archive(repo, key, manifest, name, cache=cache, create=True,
                          checkpoint_interval=0)
        cp = ChunksProcessor(cache=cache, key=key, add_item=archive.add_item,
                             write_checkpoint=archive.write_checkpoint,
                             checkpoint_interval=0, rechunkify=False)
        chunker = get_chunker(*CHUNKER_PARAMS, seed=key.chunk_seed, sparse=False)
        volume = receive(archive, cp, cache, chunker)
        archive.save(additional_metadata={"hostname": device})
        print(archive.stats.nfiles, volume)
