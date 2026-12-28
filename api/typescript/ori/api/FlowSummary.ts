import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'
import {Budget, Budget_JsonCodec, Budget_UEBACodec} from './Budget'
import {TaskRef, TaskRef_JsonCodec, TaskRef_UEBACodec} from './TaskRef'
import {Wait, Wait_JsonCodec, Wait_UEBACodec} from './Wait'

export class FlowSummary implements BaboonGeneratedLatest {
    private readonly _project: string | undefined;
    private readonly _taskId: string;
    private readonly _state: string;
    private readonly _revision: bigint;
    private readonly _title: string;
    private readonly _checkpoint: string | undefined;
    private readonly _wait: Wait | undefined;
    private readonly _outcome: string | undefined;
    private readonly _budget: Budget | undefined;
    private readonly _since: string | undefined;
    private readonly _budgetRoot: string | undefined;
    private readonly _taskBlocked: boolean | undefined;
    private readonly _ancestors: Array<TaskRef>;
    private readonly _ancestorsOmitted: bigint;

    constructor(project: string | undefined, taskId: string, state: string, revision: bigint, title: string, checkpoint: string | undefined, wait: Wait | undefined, outcome: string | undefined, budget: Budget | undefined, since: string | undefined, budgetRoot: string | undefined, taskBlocked: boolean | undefined, ancestors: Array<TaskRef>, ancestorsOmitted: bigint) {
        this._project = project
        this._taskId = taskId
        this._state = state
        this._revision = revision
        this._title = title
        this._checkpoint = checkpoint
        this._wait = wait
        this._outcome = outcome
        this._budget = budget
        this._since = since
        this._budgetRoot = budgetRoot
        this._taskBlocked = taskBlocked
        this._ancestors = ancestors
        this._ancestorsOmitted = ancestorsOmitted
    }

    public get project(): string | undefined {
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
    public get title(): string {
        return this._title;
    }
    public get checkpoint(): string | undefined {
        return this._checkpoint;
    }
    public get wait(): Wait | undefined {
        return this._wait;
    }
    public get outcome(): string | undefined {
        return this._outcome;
    }
    public get budget(): Budget | undefined {
        return this._budget;
    }
    public get since(): string | undefined {
        return this._since;
    }
    public get budgetRoot(): string | undefined {
        return this._budgetRoot;
    }
    public get taskBlocked(): boolean | undefined {
        return this._taskBlocked;
    }
    public get ancestors(): Array<TaskRef> {
        return this._ancestors;
    }
    public get ancestorsOmitted(): bigint {
        return this._ancestorsOmitted;
    }

    public toJSON(): Record<string, unknown> {
        return {
            project: this._project !== undefined ? this._project : undefined,
            taskId: this._taskId,
            state: this._state,
            revision: this._revision,
            title: this._title,
            checkpoint: this._checkpoint !== undefined ? this._checkpoint : undefined,
            wait: this._wait !== undefined ? this._wait : undefined,
            outcome: this._outcome !== undefined ? this._outcome : undefined,
            budget: this._budget !== undefined ? this._budget : undefined,
            since: this._since !== undefined ? this._since : undefined,
            budgetRoot: this._budgetRoot !== undefined ? this._budgetRoot : undefined,
            taskBlocked: this._taskBlocked !== undefined ? this._taskBlocked : undefined,
            ancestors: this._ancestors,
            ancestorsOmitted: this._ancestorsOmitted
        };
    }

    public with(overrides: {project?: string | undefined; taskId?: string; state?: string; revision?: bigint; title?: string; checkpoint?: string | undefined; wait?: Wait | undefined; outcome?: string | undefined; budget?: Budget | undefined; since?: string | undefined; budgetRoot?: string | undefined; taskBlocked?: boolean | undefined; ancestors?: Array<TaskRef>; ancestorsOmitted?: bigint}): FlowSummary {
        return new FlowSummary(
            'project' in overrides ? overrides.project! : this._project,
            'taskId' in overrides ? overrides.taskId! : this._taskId,
            'state' in overrides ? overrides.state! : this._state,
            'revision' in overrides ? overrides.revision! : this._revision,
            'title' in overrides ? overrides.title! : this._title,
            'checkpoint' in overrides ? overrides.checkpoint! : this._checkpoint,
            'wait' in overrides ? overrides.wait! : this._wait,
            'outcome' in overrides ? overrides.outcome! : this._outcome,
            'budget' in overrides ? overrides.budget! : this._budget,
            'since' in overrides ? overrides.since! : this._since,
            'budgetRoot' in overrides ? overrides.budgetRoot! : this._budgetRoot,
            'taskBlocked' in overrides ? overrides.taskBlocked! : this._taskBlocked,
            'ancestors' in overrides ? overrides.ancestors! : this._ancestors,
            'ancestorsOmitted' in overrides ? overrides.ancestorsOmitted! : this._ancestorsOmitted
        );
    }

    public static fromPlain(obj: {project: string | undefined; taskId: string; state: string; revision: bigint; title: string; checkpoint: string | undefined; wait: Wait | undefined; outcome: string | undefined; budget: Budget | undefined; since: string | undefined; budgetRoot: string | undefined; taskBlocked: boolean | undefined; ancestors: Array<TaskRef>; ancestorsOmitted: bigint}): FlowSummary {
        return new FlowSummary(
            obj.project,
            obj.taskId,
            obj.state,
            obj.revision,
            obj.title,
            obj.checkpoint,
            obj.wait,
            obj.outcome,
            obj.budget,
            obj.since,
            obj.budgetRoot,
            obj.taskBlocked,
            obj.ancestors,
            obj.ancestorsOmitted
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return FlowSummary.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return FlowSummary.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#FlowSummary'
    public baboonTypeIdentifier() {
        return FlowSummary.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return FlowSummary.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return FlowSummary.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return FlowSummary.BaboonMinReaderVersions
    }
    public static jsonCodec(): FlowSummary_JsonCodec {
        return FlowSummary_JsonCodec.instance
    }
    public static binCodec(): FlowSummary_UEBACodec {
        return FlowSummary_UEBACodec.instance
    }
}

export class FlowSummary_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: FlowSummary): unknown {
        if (this !== FlowSummary_JsonCodec.lazyInstance.value) {
          return FlowSummary_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "project": value.project === undefined ? null : value.project,
            "taskId": value.taskId,
            "state": value.state,
            "revision": value.revision.toString(),
            "title": value.title,
            "checkpoint": value.checkpoint === undefined ? null : value.checkpoint,
            "wait": value.wait === undefined ? null : Wait_JsonCodec.instance.encode(BaboonCodecContext.Default, value.wait),
            "outcome": value.outcome === undefined ? null : value.outcome,
            "budget": value.budget === undefined ? null : Budget_JsonCodec.instance.encode(BaboonCodecContext.Default, value.budget),
            "since": value.since === undefined ? null : value.since,
            "budgetRoot": value.budgetRoot === undefined ? null : value.budgetRoot,
            "taskBlocked": value.taskBlocked === undefined ? null : value.taskBlocked,
            "ancestors": Array.from(value.ancestors).map(item => TaskRef_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
            "ancestorsOmitted": value.ancestorsOmitted.toString(),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): FlowSummary {
        if (this !== FlowSummary_JsonCodec .lazyInstance.value) {
            return FlowSummary_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new FlowSummary (
            obj["project"] === undefined || obj["project"] === null ? undefined : obj["project"] === undefined || obj["project"] === null ? undefined : obj["project"] as string,
            obj["taskId"] as string,
            obj["state"] as string,
            BaboonInt64.read(obj["revision"], "i64/u64"),
            obj["title"] as string,
            obj["checkpoint"] === undefined || obj["checkpoint"] === null ? undefined : obj["checkpoint"] === undefined || obj["checkpoint"] === null ? undefined : obj["checkpoint"] as string,
            obj["wait"] === undefined || obj["wait"] === null ? undefined : obj["wait"] === undefined || obj["wait"] === null ? undefined : Wait_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["wait"]),
            obj["outcome"] === undefined || obj["outcome"] === null ? undefined : obj["outcome"] === undefined || obj["outcome"] === null ? undefined : obj["outcome"] as string,
            obj["budget"] === undefined || obj["budget"] === null ? undefined : obj["budget"] === undefined || obj["budget"] === null ? undefined : Budget_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["budget"]),
            obj["since"] === undefined || obj["since"] === null ? undefined : obj["since"] === undefined || obj["since"] === null ? undefined : obj["since"] as string,
            obj["budgetRoot"] === undefined || obj["budgetRoot"] === null ? undefined : obj["budgetRoot"] === undefined || obj["budgetRoot"] === null ? undefined : obj["budgetRoot"] as string,
            obj["taskBlocked"] === undefined || obj["taskBlocked"] === null ? undefined : obj["taskBlocked"] === undefined || obj["taskBlocked"] === null ? undefined : obj["taskBlocked"] as boolean,
            (obj["ancestors"] as unknown[]).map(item => TaskRef_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
            BaboonInt64.read(obj["ancestorsOmitted"], "i64/u64"),
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return FlowSummary_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return FlowSummary_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#FlowSummary'
    public baboonTypeIdentifier() {
        return FlowSummary_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new FlowSummary_JsonCodec())
    public static get instance(): FlowSummary_JsonCodec {
        return FlowSummary_JsonCodec.lazyInstance.value
    }
}

export class FlowSummary_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: FlowSummary, writer: BaboonBinWriter): void {
        if (this !== FlowSummary_UEBACodec.lazyInstance.value) {
            FlowSummary_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.project === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.project);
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
                BinTools.writeString(buffer, value.title);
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
                if (value.budgetRoot === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.budgetRoot);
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
                if (value.taskBlocked === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeBool(buffer, value.taskBlocked);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([2, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeI32(buffer, Array.from(value.ancestors).length);
            for (const item of value.ancestors) {
                TaskRef_UEBACodec.instance.encode(ctx, item, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.ancestorsOmitted);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            if (value.project === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.project);
            }
            BinTools.writeString(writer, value.taskId);
            BinTools.writeString(writer, value.state);
            BinTools.writeI64(writer, value.revision);
            BinTools.writeString(writer, value.title);
            if (value.checkpoint === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.checkpoint);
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
            if (value.budget === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                Budget_UEBACodec.instance.encode(ctx, value.budget, writer);
            }
            if (value.since === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.since);
            }
            if (value.budgetRoot === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.budgetRoot);
            }
            if (value.taskBlocked === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeBool(writer, value.taskBlocked);
            }
            BinTools.writeI32(writer, Array.from(value.ancestors).length);
            for (const item of value.ancestors) {
                TaskRef_UEBACodec.instance.encode(ctx, item, writer);
            }
            BinTools.writeI64(writer, value.ancestorsOmitted);
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): FlowSummary {
        if (this !== FlowSummary_UEBACodec .lazyInstance.value) {
            return FlowSummary_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 12);
        if (ctx.useIndices && indexCount !== 12) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const project = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const taskId = BinTools.readString(reader);
        const state = BinTools.readString(reader);
        const revision = BinTools.readI64(reader);
        const title = BinTools.readString(reader);
        const checkpoint = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const wait = (BinTools.readByte(reader) === 0 ? undefined : Wait_UEBACodec.instance.decode(ctx, reader));
        const outcome = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const budget = (BinTools.readByte(reader) === 0 ? undefined : Budget_UEBACodec.instance.decode(ctx, reader));
        const since = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const budgetRoot = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const taskBlocked = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readBool(reader));
        const ancestors = Array.from({ length: BinTools.readI32(reader) }, () => TaskRef_UEBACodec.instance.decode(ctx, reader));
        const ancestorsOmitted = BinTools.readI64(reader);
        return new FlowSummary(
            project,
            taskId,
            state,
            revision,
            title,
            checkpoint,
            wait,
            outcome,
            budget,
            since,
            budgetRoot,
            taskBlocked,
            ancestors,
            ancestorsOmitted,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return FlowSummary_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return FlowSummary_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#FlowSummary'
    public baboonTypeIdentifier() {
        return FlowSummary_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new FlowSummary_UEBACodec())
    public static get instance(): FlowSummary_UEBACodec {
        return FlowSummary_UEBACodec.lazyInstance.value
    }
}