import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'
import {Budget, Budget_JsonCodec, Budget_UEBACodec} from './Budget'
import {Continuation, Continuation_JsonCodec, Continuation_UEBACodec} from './Continuation'
import {Wait, Wait_JsonCodec, Wait_UEBACodec} from './Wait'

export class ContextFlow implements BaboonGeneratedLatest {
    private readonly _state: string;
    private readonly _revision: bigint;
    private readonly _since: string | undefined;
    private readonly _wait: Wait | undefined;
    private readonly _checkpoint: string | undefined;
    private readonly _next: string | undefined;
    private readonly _outcome: string | undefined;
    private readonly _budgetRoot: string;
    private readonly _budgetRevision: bigint;
    private readonly _budget: Budget | undefined;
    private readonly _continuations: Array<Continuation> | undefined;

    constructor(state: string, revision: bigint, since: string | undefined, wait: Wait | undefined, checkpoint: string | undefined, next: string | undefined, outcome: string | undefined, budgetRoot: string, budgetRevision: bigint, budget: Budget | undefined, continuations: Array<Continuation> | undefined) {
        this._state = state
        this._revision = revision
        this._since = since
        this._wait = wait
        this._checkpoint = checkpoint
        this._next = next
        this._outcome = outcome
        this._budgetRoot = budgetRoot
        this._budgetRevision = budgetRevision
        this._budget = budget
        this._continuations = continuations
    }

    public get state(): string {
        return this._state;
    }
    public get revision(): bigint {
        return this._revision;
    }
    public get since(): string | undefined {
        return this._since;
    }
    public get wait(): Wait | undefined {
        return this._wait;
    }
    public get checkpoint(): string | undefined {
        return this._checkpoint;
    }
    public get next(): string | undefined {
        return this._next;
    }
    public get outcome(): string | undefined {
        return this._outcome;
    }
    public get budgetRoot(): string {
        return this._budgetRoot;
    }
    public get budgetRevision(): bigint {
        return this._budgetRevision;
    }
    public get budget(): Budget | undefined {
        return this._budget;
    }
    public get continuations(): Array<Continuation> | undefined {
        return this._continuations;
    }

    public toJSON(): Record<string, unknown> {
        return {
            state: this._state,
            revision: this._revision,
            since: this._since !== undefined ? this._since : undefined,
            wait: this._wait !== undefined ? this._wait : undefined,
            checkpoint: this._checkpoint !== undefined ? this._checkpoint : undefined,
            next: this._next !== undefined ? this._next : undefined,
            outcome: this._outcome !== undefined ? this._outcome : undefined,
            budgetRoot: this._budgetRoot,
            budgetRevision: this._budgetRevision,
            budget: this._budget !== undefined ? this._budget : undefined,
            continuations: this._continuations !== undefined ? this._continuations : undefined
        };
    }

    public with(overrides: {state?: string; revision?: bigint; since?: string | undefined; wait?: Wait | undefined; checkpoint?: string | undefined; next?: string | undefined; outcome?: string | undefined; budgetRoot?: string; budgetRevision?: bigint; budget?: Budget | undefined; continuations?: Array<Continuation> | undefined}): ContextFlow {
        return new ContextFlow(
            'state' in overrides ? overrides.state! : this._state,
            'revision' in overrides ? overrides.revision! : this._revision,
            'since' in overrides ? overrides.since! : this._since,
            'wait' in overrides ? overrides.wait! : this._wait,
            'checkpoint' in overrides ? overrides.checkpoint! : this._checkpoint,
            'next' in overrides ? overrides.next! : this._next,
            'outcome' in overrides ? overrides.outcome! : this._outcome,
            'budgetRoot' in overrides ? overrides.budgetRoot! : this._budgetRoot,
            'budgetRevision' in overrides ? overrides.budgetRevision! : this._budgetRevision,
            'budget' in overrides ? overrides.budget! : this._budget,
            'continuations' in overrides ? overrides.continuations! : this._continuations
        );
    }

    public static fromPlain(obj: {state: string; revision: bigint; since: string | undefined; wait: Wait | undefined; checkpoint: string | undefined; next: string | undefined; outcome: string | undefined; budgetRoot: string; budgetRevision: bigint; budget: Budget | undefined; continuations: Array<Continuation> | undefined}): ContextFlow {
        return new ContextFlow(
            obj.state,
            obj.revision,
            obj.since,
            obj.wait,
            obj.checkpoint,
            obj.next,
            obj.outcome,
            obj.budgetRoot,
            obj.budgetRevision,
            obj.budget,
            obj.continuations
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ContextFlow.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ContextFlow.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ContextFlow'
    public baboonTypeIdentifier() {
        return ContextFlow.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return ContextFlow.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return ContextFlow.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return ContextFlow.BaboonMinReaderVersions
    }
    public static jsonCodec(): ContextFlow_JsonCodec {
        return ContextFlow_JsonCodec.instance
    }
    public static binCodec(): ContextFlow_UEBACodec {
        return ContextFlow_UEBACodec.instance
    }
}

export class ContextFlow_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: ContextFlow): unknown {
        if (this !== ContextFlow_JsonCodec.lazyInstance.value) {
          return ContextFlow_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "state": value.state,
            "revision": value.revision.toString(),
            "since": value.since === undefined ? null : value.since,
            "wait": value.wait === undefined ? null : Wait_JsonCodec.instance.encode(BaboonCodecContext.Default, value.wait),
            "checkpoint": value.checkpoint === undefined ? null : value.checkpoint,
            "next": value.next === undefined ? null : value.next,
            "outcome": value.outcome === undefined ? null : value.outcome,
            "budgetRoot": value.budgetRoot,
            "budgetRevision": value.budgetRevision.toString(),
            "budget": value.budget === undefined ? null : Budget_JsonCodec.instance.encode(BaboonCodecContext.Default, value.budget),
            "continuations": value.continuations === undefined ? null : Array.from(value.continuations).map(item => Continuation_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): ContextFlow {
        if (this !== ContextFlow_JsonCodec .lazyInstance.value) {
            return ContextFlow_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new ContextFlow (
            obj["state"] as string,
            BaboonInt64.read(obj["revision"], "i64/u64"),
            obj["since"] === undefined || obj["since"] === null ? undefined : obj["since"] === undefined || obj["since"] === null ? undefined : obj["since"] as string,
            obj["wait"] === undefined || obj["wait"] === null ? undefined : obj["wait"] === undefined || obj["wait"] === null ? undefined : Wait_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["wait"]),
            obj["checkpoint"] === undefined || obj["checkpoint"] === null ? undefined : obj["checkpoint"] === undefined || obj["checkpoint"] === null ? undefined : obj["checkpoint"] as string,
            obj["next"] === undefined || obj["next"] === null ? undefined : obj["next"] === undefined || obj["next"] === null ? undefined : obj["next"] as string,
            obj["outcome"] === undefined || obj["outcome"] === null ? undefined : obj["outcome"] === undefined || obj["outcome"] === null ? undefined : obj["outcome"] as string,
            obj["budgetRoot"] as string,
            BaboonInt64.read(obj["budgetRevision"], "i64/u64"),
            obj["budget"] === undefined || obj["budget"] === null ? undefined : obj["budget"] === undefined || obj["budget"] === null ? undefined : Budget_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["budget"]),
            obj["continuations"] === undefined || obj["continuations"] === null ? undefined : obj["continuations"] === undefined || obj["continuations"] === null ? undefined : (obj["continuations"] as unknown[]).map(item => Continuation_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ContextFlow_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ContextFlow_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ContextFlow'
    public baboonTypeIdentifier() {
        return ContextFlow_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new ContextFlow_JsonCodec())
    public static get instance(): ContextFlow_JsonCodec {
        return ContextFlow_JsonCodec.lazyInstance.value
    }
}

export class ContextFlow_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: ContextFlow, writer: BaboonBinWriter): void {
        if (this !== ContextFlow_UEBACodec.lazyInstance.value) {
            ContextFlow_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.state);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.revision);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.since === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.since);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.wait === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                Wait_UEBACodec.instance.encode(ctx, value.wait, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.checkpoint === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.checkpoint);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.next === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.next);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.outcome === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.outcome);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.budgetRoot);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.budgetRevision);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.budget === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                Budget_UEBACodec.instance.encode(ctx, value.budget, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.continuations === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI32(buffer, Array.from(value.continuations).length);
                for (const item of value.continuations) {
                    Continuation_UEBACodec.instance.encode(ctx, item, buffer);
                }
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeString(writer, value.state);
            BinTools.writeI64(writer, value.revision);
            if (value.since === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.since);
            }
            if (value.wait === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                Wait_UEBACodec.instance.encode(ctx, value.wait, writer);
            }
            if (value.checkpoint === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.checkpoint);
            }
            if (value.next === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.next);
            }
            if (value.outcome === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.outcome);
            }
            BinTools.writeString(writer, value.budgetRoot);
            BinTools.writeI64(writer, value.budgetRevision);
            if (value.budget === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                Budget_UEBACodec.instance.encode(ctx, value.budget, writer);
            }
            if (value.continuations === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI32(writer, Array.from(value.continuations).length);
                for (const item of value.continuations) {
                    Continuation_UEBACodec.instance.encode(ctx, item, writer);
                }
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): ContextFlow {
        if (this !== ContextFlow_UEBACodec .lazyInstance.value) {
            return ContextFlow_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 9);
        if (ctx.useIndices && indexCount !== 9) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const state = BinTools.readString(reader);
        const revision = BinTools.readI64(reader);
        const since = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const wait = (BinTools.readByte(reader) === 0 ? undefined : Wait_UEBACodec.instance.decode(ctx, reader));
        const checkpoint = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const next = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const outcome = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const budgetRoot = BinTools.readString(reader);
        const budgetRevision = BinTools.readI64(reader);
        const budget = (BinTools.readByte(reader) === 0 ? undefined : Budget_UEBACodec.instance.decode(ctx, reader));
        const continuations = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => Continuation_UEBACodec.instance.decode(ctx, reader)));
        return new ContextFlow(
            state,
            revision,
            since,
            wait,
            checkpoint,
            next,
            outcome,
            budgetRoot,
            budgetRevision,
            budget,
            continuations,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return ContextFlow_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return ContextFlow_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#ContextFlow'
    public baboonTypeIdentifier() {
        return ContextFlow_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new ContextFlow_UEBACodec())
    public static get instance(): ContextFlow_UEBACodec {
        return ContextFlow_UEBACodec.lazyInstance.value
    }
}