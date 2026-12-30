import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'
import {Budget, Budget_JsonCodec, Budget_UEBACodec} from './Budget'
import {Continuation, Continuation_JsonCodec, Continuation_UEBACodec} from './Continuation'
import {OpenPass, OpenPass_JsonCodec, OpenPass_UEBACodec} from './OpenPass'
import {Wait, Wait_JsonCodec, Wait_UEBACodec} from './Wait'

export class Flow implements BaboonGeneratedLatest {
    private readonly _project: string;
    private readonly _taskId: string;
    private readonly _state: string;
    private readonly _revision: bigint;
    private readonly _checkpoint: string | undefined;
    private readonly _next: string | undefined;
    private readonly _wait: Wait | undefined;
    private readonly _outcome: string | undefined;
    private readonly _previousState: string | undefined;
    private readonly _openPasses: Array<OpenPass>;
    private readonly _since: string | undefined;
    private readonly _budgetRevision: bigint | undefined;
    private readonly _budget: Budget | undefined;
    private readonly _continuations: Array<Continuation> | undefined;
    private readonly _flowStartEvent: string | undefined;

    constructor(project: string, taskId: string, state: string, revision: bigint, checkpoint: string | undefined, next: string | undefined, wait: Wait | undefined, outcome: string | undefined, previousState: string | undefined, openPasses: Array<OpenPass>, since: string | undefined, budgetRevision: bigint | undefined, budget: Budget | undefined, continuations: Array<Continuation> | undefined, flowStartEvent: string | undefined) {
        this._project = project
        this._taskId = taskId
        this._state = state
        this._revision = revision
        this._checkpoint = checkpoint
        this._next = next
        this._wait = wait
        this._outcome = outcome
        this._previousState = previousState
        this._openPasses = openPasses
        this._since = since
        this._budgetRevision = budgetRevision
        this._budget = budget
        this._continuations = continuations
        this._flowStartEvent = flowStartEvent
    }

    public get project(): string {
        return this._project;
    }
    public get taskId(): string {
        return this._taskId;
    }
    public get state(): string {
        return this._state;
    }
    public get revision(): bigint {
        return this._revision;
    }
    public get checkpoint(): string | undefined {
        return this._checkpoint;
    }
    public get next(): string | undefined {
        return this._next;
    }
    public get wait(): Wait | undefined {
        return this._wait;
    }
    public get outcome(): string | undefined {
        return this._outcome;
    }
    public get previousState(): string | undefined {
        return this._previousState;
    }
    public get openPasses(): Array<OpenPass> {
        return this._openPasses;
    }
    public get since(): string | undefined {
        return this._since;
    }
    public get budgetRevision(): bigint | undefined {
        return this._budgetRevision;
    }
    public get budget(): Budget | undefined {
        return this._budget;
    }
    public get continuations(): Array<Continuation> | undefined {
        return this._continuations;
    }
    public get flowStartEvent(): string | undefined {
        return this._flowStartEvent;
    }

    public toJSON(): Record<string, unknown> {
        return {
            project: this._project,
            taskId: this._taskId,
            state: this._state,
            revision: this._revision,
            checkpoint: this._checkpoint !== undefined ? this._checkpoint : undefined,
            next: this._next !== undefined ? this._next : undefined,
            wait: this._wait !== undefined ? this._wait : undefined,
            outcome: this._outcome !== undefined ? this._outcome : undefined,
            previousState: this._previousState !== undefined ? this._previousState : undefined,
            openPasses: this._openPasses,
            since: this._since !== undefined ? this._since : undefined,
            budgetRevision: this._budgetRevision !== undefined ? this._budgetRevision : undefined,
            budget: this._budget !== undefined ? this._budget : undefined,
            continuations: this._continuations !== undefined ? this._continuations : undefined,
            flowStartEvent: this._flowStartEvent !== undefined ? this._flowStartEvent : undefined
        };
    }

    public with(overrides: {project?: string; taskId?: string; state?: string; revision?: bigint; checkpoint?: string | undefined; next?: string | undefined; wait?: Wait | undefined; outcome?: string | undefined; previousState?: string | undefined; openPasses?: Array<OpenPass>; since?: string | undefined; budgetRevision?: bigint | undefined; budget?: Budget | undefined; continuations?: Array<Continuation> | undefined; flowStartEvent?: string | undefined}): Flow {
        return new Flow(
            'project' in overrides ? overrides.project! : this._project,
            'taskId' in overrides ? overrides.taskId! : this._taskId,
            'state' in overrides ? overrides.state! : this._state,
            'revision' in overrides ? overrides.revision! : this._revision,
            'checkpoint' in overrides ? overrides.checkpoint! : this._checkpoint,
            'next' in overrides ? overrides.next! : this._next,
            'wait' in overrides ? overrides.wait! : this._wait,
            'outcome' in overrides ? overrides.outcome! : this._outcome,
            'previousState' in overrides ? overrides.previousState! : this._previousState,
            'openPasses' in overrides ? overrides.openPasses! : this._openPasses,
            'since' in overrides ? overrides.since! : this._since,
            'budgetRevision' in overrides ? overrides.budgetRevision! : this._budgetRevision,
            'budget' in overrides ? overrides.budget! : this._budget,
            'continuations' in overrides ? overrides.continuations! : this._continuations,
            'flowStartEvent' in overrides ? overrides.flowStartEvent! : this._flowStartEvent
        );
    }

    public static fromPlain(obj: {project: string; taskId: string; state: string; revision: bigint; checkpoint: string | undefined; next: string | undefined; wait: Wait | undefined; outcome: string | undefined; previousState: string | undefined; openPasses: Array<OpenPass>; since: string | undefined; budgetRevision: bigint | undefined; budget: Budget | undefined; continuations: Array<Continuation> | undefined; flowStartEvent: string | undefined}): Flow {
        return new Flow(
            obj.project,
            obj.taskId,
            obj.state,
            obj.revision,
            obj.checkpoint,
            obj.next,
            obj.wait,
            obj.outcome,
            obj.previousState,
            obj.openPasses,
            obj.since,
            obj.budgetRevision,
            obj.budget,
            obj.continuations,
            obj.flowStartEvent
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Flow.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Flow.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#Flow'
    public baboonTypeIdentifier() {
        return Flow.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return Flow.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return Flow.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return Flow.BaboonMinReaderVersions
    }
    public static jsonCodec(): Flow_JsonCodec {
        return Flow_JsonCodec.instance
    }
    public static binCodec(): Flow_UEBACodec {
        return Flow_UEBACodec.instance
    }
}

export class Flow_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: Flow): unknown {
        if (this !== Flow_JsonCodec.lazyInstance.value) {
          return Flow_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "project": value.project,
            "taskId": value.taskId,
            "state": value.state,
            "revision": value.revision.toString(),
            "checkpoint": value.checkpoint === undefined ? null : value.checkpoint,
            "next": value.next === undefined ? null : value.next,
            "wait": value.wait === undefined ? null : Wait_JsonCodec.instance.encode(BaboonCodecContext.Default, value.wait),
            "outcome": value.outcome === undefined ? null : value.outcome,
            "previousState": value.previousState === undefined ? null : value.previousState,
            "openPasses": Array.from(value.openPasses).map(item => OpenPass_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
            "since": value.since === undefined ? null : value.since,
            "budgetRevision": value.budgetRevision === undefined ? null : value.budgetRevision.toString(),
            "budget": value.budget === undefined ? null : Budget_JsonCodec.instance.encode(BaboonCodecContext.Default, value.budget),
            "continuations": value.continuations === undefined ? null : Array.from(value.continuations).map(item => Continuation_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
            "flowStartEvent": value.flowStartEvent === undefined ? null : value.flowStartEvent,
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): Flow {
        if (this !== Flow_JsonCodec .lazyInstance.value) {
            return Flow_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new Flow (
            obj["project"] as string,
            obj["taskId"] as string,
            obj["state"] as string,
            BaboonInt64.read(obj["revision"], "i64/u64"),
            obj["checkpoint"] === undefined || obj["checkpoint"] === null ? undefined : obj["checkpoint"] === undefined || obj["checkpoint"] === null ? undefined : obj["checkpoint"] as string,
            obj["next"] === undefined || obj["next"] === null ? undefined : obj["next"] === undefined || obj["next"] === null ? undefined : obj["next"] as string,
            obj["wait"] === undefined || obj["wait"] === null ? undefined : obj["wait"] === undefined || obj["wait"] === null ? undefined : Wait_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["wait"]),
            obj["outcome"] === undefined || obj["outcome"] === null ? undefined : obj["outcome"] === undefined || obj["outcome"] === null ? undefined : obj["outcome"] as string,
            obj["previousState"] === undefined || obj["previousState"] === null ? undefined : obj["previousState"] === undefined || obj["previousState"] === null ? undefined : obj["previousState"] as string,
            (obj["openPasses"] as unknown[]).map(item => OpenPass_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
            obj["since"] === undefined || obj["since"] === null ? undefined : obj["since"] === undefined || obj["since"] === null ? undefined : obj["since"] as string,
            obj["budgetRevision"] === undefined || obj["budgetRevision"] === null ? undefined : obj["budgetRevision"] === undefined || obj["budgetRevision"] === null ? undefined : BaboonInt64.read(obj["budgetRevision"], "i64/u64"),
            obj["budget"] === undefined || obj["budget"] === null ? undefined : obj["budget"] === undefined || obj["budget"] === null ? undefined : Budget_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["budget"]),
            obj["continuations"] === undefined || obj["continuations"] === null ? undefined : obj["continuations"] === undefined || obj["continuations"] === null ? undefined : (obj["continuations"] as unknown[]).map(item => Continuation_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
            obj["flowStartEvent"] === undefined || obj["flowStartEvent"] === null ? undefined : obj["flowStartEvent"] === undefined || obj["flowStartEvent"] === null ? undefined : obj["flowStartEvent"] as string,
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Flow_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Flow_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#Flow'
    public baboonTypeIdentifier() {
        return Flow_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Flow_JsonCodec())
    public static get instance(): Flow_JsonCodec {
        return Flow_JsonCodec.lazyInstance.value
    }
}

export class Flow_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: Flow, writer: BaboonBinWriter): void {
        if (this !== Flow_UEBACodec.lazyInstance.value) {
            Flow_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.project);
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
                BinTools.writeString(buffer, value.taskId);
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
                if (value.previousState === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.previousState);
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
                BinTools.writeI32(buffer, Array.from(value.openPasses).length);
            for (const item of value.openPasses) {
                OpenPass_UEBACodec.instance.encode(ctx, item, buffer);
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
                if (value.budgetRevision === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.budgetRevision);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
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
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.flowStartEvent === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.flowStartEvent);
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
            BinTools.writeString(writer, value.project);
            BinTools.writeString(writer, value.taskId);
            BinTools.writeString(writer, value.state);
            BinTools.writeI64(writer, value.revision);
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
            if (value.wait === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                Wait_UEBACodec.instance.encode(ctx, value.wait, writer);
            }
            if (value.outcome === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.outcome);
            }
            if (value.previousState === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.previousState);
            }
            BinTools.writeI32(writer, Array.from(value.openPasses).length);
            for (const item of value.openPasses) {
                OpenPass_UEBACodec.instance.encode(ctx, item, writer);
            }
            if (value.since === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.since);
            }
            if (value.budgetRevision === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.budgetRevision);
            }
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
            if (value.flowStartEvent === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.flowStartEvent);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): Flow {
        if (this !== Flow_UEBACodec .lazyInstance.value) {
            return Flow_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 14);
        if (ctx.useIndices && indexCount !== 14) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const project = BinTools.readString(reader);
        const taskId = BinTools.readString(reader);
        const state = BinTools.readString(reader);
        const revision = BinTools.readI64(reader);
        const checkpoint = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const next = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const wait = (BinTools.readByte(reader) === 0 ? undefined : Wait_UEBACodec.instance.decode(ctx, reader));
        const outcome = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const previousState = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const openPasses = Array.from({ length: BinTools.readI32(reader) }, () => OpenPass_UEBACodec.instance.decode(ctx, reader));
        const since = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const budgetRevision = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const budget = (BinTools.readByte(reader) === 0 ? undefined : Budget_UEBACodec.instance.decode(ctx, reader));
        const continuations = (BinTools.readByte(reader) === 0 ? undefined : Array.from({ length: BinTools.readI32(reader) }, () => Continuation_UEBACodec.instance.decode(ctx, reader)));
        const flowStartEvent = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        return new Flow(
            project,
            taskId,
            state,
            revision,
            checkpoint,
            next,
            wait,
            outcome,
            previousState,
            openPasses,
            since,
            budgetRevision,
            budget,
            continuations,
            flowStartEvent,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return Flow_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return Flow_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#Flow'
    public baboonTypeIdentifier() {
        return Flow_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new Flow_UEBACodec())
    public static get instance(): Flow_UEBACodec {
        return Flow_UEBACodec.lazyInstance.value
    }
}