import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'

export class TaskCounts implements BaboonGeneratedLatest {
    private readonly _children: bigint;
    private readonly _childDone: bigint;
    private readonly _childTotal: bigint;
    private readonly _decisions: bigint;
    private readonly _notes: bigint;
    private readonly _logs: bigint;
    private readonly _artifacts: bigint;
    private readonly _links: bigint;

    constructor(children: bigint, childDone: bigint, childTotal: bigint, decisions: bigint, notes: bigint, logs: bigint, artifacts: bigint, links: bigint) {
        this._children = children
        this._childDone = childDone
        this._childTotal = childTotal
        this._decisions = decisions
        this._notes = notes
        this._logs = logs
        this._artifacts = artifacts
        this._links = links
    }

    public get children(): bigint {
        return this._children;
    }
    public get childDone(): bigint {
        return this._childDone;
    }
    public get childTotal(): bigint {
        return this._childTotal;
    }
    public get decisions(): bigint {
        return this._decisions;
    }
    public get notes(): bigint {
        return this._notes;
    }
    public get logs(): bigint {
        return this._logs;
    }
    public get artifacts(): bigint {
        return this._artifacts;
    }
    public get links(): bigint {
        return this._links;
    }

    public toJSON(): Record<string, unknown> {
        return {
            children: this._children,
            childDone: this._childDone,
            childTotal: this._childTotal,
            decisions: this._decisions,
            notes: this._notes,
            logs: this._logs,
            artifacts: this._artifacts,
            links: this._links
        };
    }

    public with(overrides: {children?: bigint; childDone?: bigint; childTotal?: bigint; decisions?: bigint; notes?: bigint; logs?: bigint; artifacts?: bigint; links?: bigint}): TaskCounts {
        return new TaskCounts(
            'children' in overrides ? overrides.children! : this._children,
            'childDone' in overrides ? overrides.childDone! : this._childDone,
            'childTotal' in overrides ? overrides.childTotal! : this._childTotal,
            'decisions' in overrides ? overrides.decisions! : this._decisions,
            'notes' in overrides ? overrides.notes! : this._notes,
            'logs' in overrides ? overrides.logs! : this._logs,
            'artifacts' in overrides ? overrides.artifacts! : this._artifacts,
            'links' in overrides ? overrides.links! : this._links
        );
    }

    public static fromPlain(obj: {children: bigint; childDone: bigint; childTotal: bigint; decisions: bigint; notes: bigint; logs: bigint; artifacts: bigint; links: bigint}): TaskCounts {
        return new TaskCounts(
            obj.children,
            obj.childDone,
            obj.childTotal,
            obj.decisions,
            obj.notes,
            obj.logs,
            obj.artifacts,
            obj.links
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TaskCounts.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TaskCounts.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TaskCounts'
    public baboonTypeIdentifier() {
        return TaskCounts.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return TaskCounts.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return TaskCounts.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return TaskCounts.BaboonMinReaderVersions
    }
    public static jsonCodec(): TaskCounts_JsonCodec {
        return TaskCounts_JsonCodec.instance
    }
    public static binCodec(): TaskCounts_UEBACodec {
        return TaskCounts_UEBACodec.instance
    }
}

export class TaskCounts_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: TaskCounts): unknown {
        if (this !== TaskCounts_JsonCodec.lazyInstance.value) {
          return TaskCounts_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "children": value.children.toString(),
            "childDone": value.childDone.toString(),
            "childTotal": value.childTotal.toString(),
            "decisions": value.decisions.toString(),
            "notes": value.notes.toString(),
            "logs": value.logs.toString(),
            "artifacts": value.artifacts.toString(),
            "links": value.links.toString(),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): TaskCounts {
        if (this !== TaskCounts_JsonCodec .lazyInstance.value) {
            return TaskCounts_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new TaskCounts (
            BaboonInt64.read(obj["children"], "i64/u64"),
            BaboonInt64.read(obj["childDone"], "i64/u64"),
            BaboonInt64.read(obj["childTotal"], "i64/u64"),
            BaboonInt64.read(obj["decisions"], "i64/u64"),
            BaboonInt64.read(obj["notes"], "i64/u64"),
            BaboonInt64.read(obj["logs"], "i64/u64"),
            BaboonInt64.read(obj["artifacts"], "i64/u64"),
            BaboonInt64.read(obj["links"], "i64/u64"),
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TaskCounts_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TaskCounts_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TaskCounts'
    public baboonTypeIdentifier() {
        return TaskCounts_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new TaskCounts_JsonCodec())
    public static get instance(): TaskCounts_JsonCodec {
        return TaskCounts_JsonCodec.lazyInstance.value
    }
}

export class TaskCounts_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: TaskCounts, writer: BaboonBinWriter): void {
        if (this !== TaskCounts_UEBACodec.lazyInstance.value) {
            TaskCounts_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.children);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.childDone);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.childTotal);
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
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.notes);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.logs);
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
                
                BinTools.writeI64(buffer, value.links);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeI64(writer, value.children);
            BinTools.writeI64(writer, value.childDone);
            BinTools.writeI64(writer, value.childTotal);
            BinTools.writeI64(writer, value.decisions);
            BinTools.writeI64(writer, value.notes);
            BinTools.writeI64(writer, value.logs);
            BinTools.writeI64(writer, value.artifacts);
            BinTools.writeI64(writer, value.links);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): TaskCounts {
        if (this !== TaskCounts_UEBACodec .lazyInstance.value) {
            return TaskCounts_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 0);
        if (ctx.useIndices && indexCount !== 0) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const children = BinTools.readI64(reader);
        const childDone = BinTools.readI64(reader);
        const childTotal = BinTools.readI64(reader);
        const decisions = BinTools.readI64(reader);
        const notes = BinTools.readI64(reader);
        const logs = BinTools.readI64(reader);
        const artifacts = BinTools.readI64(reader);
        const links = BinTools.readI64(reader);
        return new TaskCounts(
            children,
            childDone,
            childTotal,
            decisions,
            notes,
            logs,
            artifacts,
            links,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TaskCounts_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TaskCounts_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TaskCounts'
    public baboonTypeIdentifier() {
        return TaskCounts_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new TaskCounts_UEBACodec())
    public static get instance(): TaskCounts_UEBACodec {
        return TaskCounts_UEBACodec.lazyInstance.value
    }
}