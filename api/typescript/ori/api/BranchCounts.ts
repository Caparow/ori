import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'

export class BranchCounts implements BaboonGeneratedLatest {
    private readonly _tasks: bigint;
    private readonly _openDecisions: bigint;
    private readonly _artifacts: bigint;
    private readonly _decisions: bigint;

    constructor(tasks: bigint, openDecisions: bigint, artifacts: bigint, decisions: bigint) {
        this._tasks = tasks
        this._openDecisions = openDecisions
        this._artifacts = artifacts
        this._decisions = decisions
    }

    public get tasks(): bigint {
        return this._tasks;
    }
    public get openDecisions(): bigint {
        return this._openDecisions;
    }
    public get artifacts(): bigint {
        return this._artifacts;
    }
    public get decisions(): bigint {
        return this._decisions;
    }

    public toJSON(): Record<string, unknown> {
        return {
            tasks: this._tasks,
            openDecisions: this._openDecisions,
            artifacts: this._artifacts,
            decisions: this._decisions
        };
    }

    public with(overrides: {tasks?: bigint; openDecisions?: bigint; artifacts?: bigint; decisions?: bigint}): BranchCounts {
        return new BranchCounts(
            'tasks' in overrides ? overrides.tasks! : this._tasks,
            'openDecisions' in overrides ? overrides.openDecisions! : this._openDecisions,
            'artifacts' in overrides ? overrides.artifacts! : this._artifacts,
            'decisions' in overrides ? overrides.decisions! : this._decisions
        );
    }

    public static fromPlain(obj: {tasks: bigint; openDecisions: bigint; artifacts: bigint; decisions: bigint}): BranchCounts {
        return new BranchCounts(
            obj.tasks,
            obj.openDecisions,
            obj.artifacts,
            obj.decisions
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return BranchCounts.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return BranchCounts.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#BranchCounts'
    public baboonTypeIdentifier() {
        return BranchCounts.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return BranchCounts.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return BranchCounts.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return BranchCounts.BaboonMinReaderVersions
    }
    public static jsonCodec(): BranchCounts_JsonCodec {
        return BranchCounts_JsonCodec.instance
    }
    public static binCodec(): BranchCounts_UEBACodec {
        return BranchCounts_UEBACodec.instance
    }
}

export class BranchCounts_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: BranchCounts): unknown {
        if (this !== BranchCounts_JsonCodec.lazyInstance.value) {
          return BranchCounts_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "tasks": value.tasks.toString(),
            "openDecisions": value.openDecisions.toString(),
            "artifacts": value.artifacts.toString(),
            "decisions": value.decisions.toString(),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): BranchCounts {
        if (this !== BranchCounts_JsonCodec .lazyInstance.value) {
            return BranchCounts_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new BranchCounts (
            BaboonInt64.read(obj["tasks"], "i64/u64"),
            BaboonInt64.read(obj["openDecisions"], "i64/u64"),
            BaboonInt64.read(obj["artifacts"], "i64/u64"),
            BaboonInt64.read(obj["decisions"], "i64/u64"),
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return BranchCounts_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return BranchCounts_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#BranchCounts'
    public baboonTypeIdentifier() {
        return BranchCounts_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new BranchCounts_JsonCodec())
    public static get instance(): BranchCounts_JsonCodec {
        return BranchCounts_JsonCodec.lazyInstance.value
    }
}

export class BranchCounts_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: BranchCounts, writer: BaboonBinWriter): void {
        if (this !== BranchCounts_UEBACodec.lazyInstance.value) {
            BranchCounts_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.tasks);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.openDecisions);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.artifacts);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.decisions);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeI64(writer, value.tasks);
            BinTools.writeI64(writer, value.openDecisions);
            BinTools.writeI64(writer, value.artifacts);
            BinTools.writeI64(writer, value.decisions);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): BranchCounts {
        if (this !== BranchCounts_UEBACodec .lazyInstance.value) {
            return BranchCounts_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 0);
        if (ctx.useIndices && indexCount !== 0) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const tasks = BinTools.readI64(reader);
        const openDecisions = BinTools.readI64(reader);
        const artifacts = BinTools.readI64(reader);
        const decisions = BinTools.readI64(reader);
        return new BranchCounts(
            tasks,
            openDecisions,
            artifacts,
            decisions,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return BranchCounts_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return BranchCounts_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#BranchCounts'
    public baboonTypeIdentifier() {
        return BranchCounts_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new BranchCounts_UEBACodec())
    public static get instance(): BranchCounts_UEBACodec {
        return BranchCounts_UEBACodec.lazyInstance.value
    }
}